//! Modèles d'import téléchargeables : xlsx (feuille « Données » + feuille « Aide ») ou CSV
//! (`;`, UTF-8 avec BOM, CRLF, lisible tel quel par Excel en français).

use rust_xlsxwriter::{Format, Workbook, XlsxError};

use crate::{
    dto::import::{ImportKind, TemplateFormat},
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::user::Role,
    services::report_export_service::ExportFile,
};

use super::{
    columns, example,
    sheet::{Column, XLSX_CONTENT_TYPE},
};

fn xlsx_err(e: XlsxError) -> AppError {
    AppError::Internal(format!("modèle xlsx : {e}"))
}

pub fn template(
    auth: &AuthUser,
    kind: ImportKind,
    format: TemplateFormat,
) -> AppResult<ExportFile> {
    auth.require_role(&[Role::Admin])?;
    let cols = columns(kind);
    if cols.is_empty() {
        return Err(AppError::BadRequest(format!(
            "type d'import non disponible : {}",
            kind.as_str()
        )));
    }
    let ex = example(kind);
    Ok(match format {
        TemplateFormat::Csv => ExportFile {
            bytes: csv(cols, ex).into_bytes(),
            content_type: "text/csv; charset=utf-8",
            filename: format!("modele-{}.csv", kind.as_str()),
        },
        TemplateFormat::Xlsx => ExportFile {
            bytes: xlsx(cols, ex)?,
            content_type: XLSX_CONTENT_TYPE,
            filename: format!("modele-{}.xlsx", kind.as_str()),
        },
    })
}

fn csv_field(v: &str) -> String {
    if v.contains([';', '"', '\n', '\r']) {
        format!("\"{}\"", v.replace('"', "\"\""))
    } else {
        v.to_owned()
    }
}

fn csv(cols: &[Column], ex: &[&str]) -> String {
    let header: Vec<String> = cols.iter().map(|c| csv_field(c.label)).collect();
    let sample: Vec<String> = ex.iter().map(|v| csv_field(v)).collect();
    format!("\u{FEFF}{}\r\n{}\r\n", header.join(";"), sample.join(";"))
}

fn xlsx(cols: &[Column], ex: &[&str]) -> AppResult<Vec<u8>> {
    let mut wb = Workbook::new();
    let bold = Format::new().set_bold();
    let data = wb.add_worksheet();
    data.set_name("Données").map_err(xlsx_err)?;
    for (i, c) in cols.iter().enumerate() {
        let col = u16::try_from(i).map_err(|e| AppError::Internal(e.to_string()))?;
        data.write_string_with_format(0, col, c.label, &bold)
            .map_err(xlsx_err)?;
        // Valeurs d'exemple en texte : aucune conversion par Excel (codes, montants).
        if let Some(v) = ex.get(i) {
            data.write_string(1, col, *v).map_err(xlsx_err)?;
        }
        data.set_column_width(col, 18).map_err(xlsx_err)?;
    }
    let help = wb.add_worksheet();
    help.set_name("Aide").map_err(xlsx_err)?;
    for (col, title) in ["Colonne", "Obligatoire", "Description"].iter().enumerate() {
        let col = u16::try_from(col).map_err(|e| AppError::Internal(e.to_string()))?;
        help.write_string_with_format(0, col, *title, &bold)
            .map_err(xlsx_err)?;
    }
    for (i, c) in cols.iter().enumerate() {
        let row = u32::try_from(i + 1).map_err(|e| AppError::Internal(e.to_string()))?;
        help.write_string(row, 0, c.label).map_err(xlsx_err)?;
        help.write_string(row, 1, if c.required { "oui" } else { "non" })
            .map_err(xlsx_err)?;
        help.write_string(row, 2, c.help).map_err(xlsx_err)?;
    }
    help.set_column_width(0, 26).map_err(xlsx_err)?;
    help.set_column_width(2, 90).map_err(xlsx_err)?;
    wb.save_to_buffer().map_err(xlsx_err)
}
