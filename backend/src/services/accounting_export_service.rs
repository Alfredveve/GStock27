//! Exports comptables : journal (CSV, Excel), grand livre et balance (Excel, PDF).
//! Montants exacts (`Decimal`) jusqu'au rendu ; « Provisoire » tant qu'un mois exporté est ouvert.

use chrono::NaiveDate;
use rust_decimal::Decimal;

use crate::{
    dto::{
        accounting::{
            BalanceExportParams, BalanceParams, EntryView, JournalExportFormat,
            JournalExportParams, JournalParams, LedgerExportParams, LedgerParams,
        },
        report::ExportFormatParam,
    },
    errors::AppResult,
    middleware::auth::AuthUser,
    repositories::settings_repo,
    services::{
        accounting_close_service as close, accounting_service,
        export_service::{self, Cell, Column, ExportFormat, Table, amounts_note},
        report_export_service::ExportFile,
    },
    state::AppState,
};

const CSV_HEADER: &str = "journal;numero;date;compte;auxiliaire;libelle;piece;debit;credit;depot";

/// Champ texte CSV. Un texte commençant par `=`, `+`, `-`, `@`, tabulation ou retour chariot
/// (codes tiers, libellés saisis par le personnel) est préfixé de `'` : le tableur l'ouvre en
/// texte, jamais en formule. Les montants passent par `csv_amount`, jamais par ici.
fn csv_field(s: &str) -> String {
    let s = if s.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{s}")
    } else {
        s.to_string()
    };
    if s.contains([';', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s
    }
}

/// Montant CSV : point décimal, sans zéros superflus (`1234.5`).
fn csv_amount(d: Decimal) -> String {
    d.normalize().to_string()
}

/// Journal au format CSV (`;`, UTF-8 avec BOM, une ligne par ligne d'écriture, CRLF).
pub fn journal_csv(entries: &[EntryView]) -> Vec<u8> {
    let mut out = String::from("\u{feff}");
    out.push_str(CSV_HEADER);
    out.push_str("\r\n");
    for e in entries {
        let date = e.date.format("%Y-%m-%d").to_string();
        for l in &e.lines {
            let fields = [
                csv_field(e.journal.as_str()),
                csv_field(e.number.as_deref().unwrap_or_default()),
                date.clone(),
                csv_field(&l.account),
                csv_field(l.auxiliary.as_deref().unwrap_or_default()),
                csv_field(&l.label),
                csv_field(&e.piece),
                csv_amount(l.debit),
                csv_amount(l.credit),
                csv_field(&e.depot_code),
            ];
            out.push_str(&fields.join(";"));
            out.push_str("\r\n");
        }
    }
    out.into_bytes()
}

fn format_of(p: ExportFormatParam) -> ExportFormat {
    match p {
        ExportFormatParam::Xlsx => ExportFormat::Xlsx,
        ExportFormatParam::Pdf => ExportFormat::Pdf,
    }
}

fn col(header: &'static str, width_mm: f32) -> Column {
    Column { header, width_mm }
}

fn opt_text(s: Option<&str>) -> Cell {
    s.map_or(Cell::Empty, |s| Cell::Text(s.to_string()))
}

fn month(d: NaiveDate) -> String {
    d.format("%Y-%m").to_string()
}

/// « AAAA-MM » ou « AAAA-MM à AAAA-MM ».
fn range_label(from: NaiveDate, to: NaiveDate) -> String {
    if from == to {
        month(from)
    } else {
        format!("{} à {}", month(from), month(to))
    }
}

fn range_file(from: NaiveDate, to: NaiveDate) -> String {
    if from == to {
        month(from)
    } else {
        format!("{}_{}", month(from), month(to))
    }
}

fn titled(base: String, provisional: bool) -> String {
    if provisional {
        format!("{base} — Provisoire")
    } else {
        base
    }
}

async fn currency_label(state: &AppState) -> AppResult<String> {
    let mut conn = state.db.acquire().await?;
    Ok(settings_repo::currency(&mut conn).await?.label)
}

/// Plage effective et caractère provisoire (après contrôle des droits par l'appelant).
async fn range(
    state: &AppState,
    from: Option<&str>,
    to: Option<&str>,
) -> AppResult<(NaiveDate, NaiveDate)> {
    let tz = &*state.business_tz;
    let mut conn = state.db.acquire().await?;
    close::resolve_range(&mut conn, tz, from, to).await
}

/// GET /accounting/journal/export — CSV ou Excel.
pub async fn journal(
    state: &AppState,
    auth: &AuthUser,
    p: JournalExportParams,
) -> AppResult<ExportFile> {
    let view = accounting_service::journal(
        state,
        auth,
        JournalParams {
            period: p.period,
            journal: p.journal,
            depot_id: p.depot_id,
        },
    )
    .await?;
    let name = format!("journal-{}", view.period);
    if p.format == JournalExportFormat::Csv {
        return Ok(ExportFile {
            bytes: journal_csv(&view.entries),
            content_type: "text/csv; charset=utf-8",
            filename: format!("{name}.csv"),
        });
    }
    let (mut debit, mut credit) = (Decimal::ZERO, Decimal::ZERO);
    let mut rows = Vec::new();
    for e in &view.entries {
        for l in &e.lines {
            debit += l.debit;
            credit += l.credit;
            rows.push(vec![
                Cell::Text(e.journal.as_str().into()),
                opt_text(e.number.as_deref()),
                Cell::Text(e.date.format("%d/%m/%Y").to_string()),
                Cell::Text(l.account.clone()),
                opt_text(l.auxiliary.as_deref()),
                Cell::Text(l.label.clone()),
                Cell::Text(e.piece.clone()),
                Cell::Money(l.debit),
                Cell::Money(l.credit),
                Cell::Text(e.depot_code.clone()),
            ]);
        }
    }
    let table = Table {
        title: titled(format!("Journal {}", view.period), view.provisional),
        subtitle: vec![format!("{} écritures", view.entries.len())],
        columns: vec![
            col("Journal", 14.0),
            col("N°", 30.0),
            col("Date", 20.0),
            col("Compte", 18.0),
            col("Auxiliaire", 22.0),
            col("Libellé", 70.0),
            col("Pièce", 34.0),
            col("Débit", 24.0),
            col("Crédit", 24.0),
            col("Dépôt", 14.0),
        ],
        rows,
        totals: Some(vec![
            Cell::Text("Total".into()),
            Cell::Empty,
            Cell::Empty,
            Cell::Empty,
            Cell::Empty,
            Cell::Empty,
            Cell::Empty,
            Cell::Money(debit),
            Cell::Money(credit),
            Cell::Empty,
        ]),
        summary: Vec::new(),
        notes: vec![amounts_note(&view.currency_label)],
        currency: Some(view.currency_label.clone()),
        portrait: false,
        header: None,
    };
    Ok(ExportFile {
        bytes: export_service::render(&table, ExportFormat::Xlsx)?,
        content_type: ExportFormat::Xlsx.content_type(),
        filename: format!("{name}.xlsx"),
    })
}

/// GET /accounting/ledger/export — Excel ou PDF.
pub async fn ledger(
    state: &AppState,
    auth: &AuthUser,
    p: LedgerExportParams,
) -> AppResult<ExportFile> {
    let format = format_of(p.format);
    let (from_p, to_p) = (p.from_period.clone(), p.to_period.clone());
    let view = close::ledger(
        state,
        auth,
        LedgerParams {
            account: p.account,
            auxiliary: p.auxiliary,
            from_period: p.from_period,
            to_period: p.to_period,
        },
    )
    .await?;
    let (from, to) = range(state, from_p.as_deref(), to_p.as_deref()).await?;
    let provisional = view.provisional;
    let mut rows = vec![vec![
        Cell::Empty,
        Cell::Empty,
        Cell::Empty,
        Cell::Empty,
        Cell::Text("Solde d'ouverture".into()),
        Cell::Empty,
        Cell::Empty,
        Cell::Empty,
        Cell::Money(view.opening),
    ]];
    for l in &view.lines {
        rows.push(vec![
            Cell::Text(l.date.format("%d/%m/%Y").to_string()),
            Cell::Text(l.journal.as_str().into()),
            opt_text(l.number.as_deref()),
            Cell::Text(l.piece.clone()),
            Cell::Text(l.label.clone()),
            opt_text(l.auxiliary.as_deref()),
            Cell::Money(l.debit),
            Cell::Money(l.credit),
            Cell::Money(l.balance),
        ]);
    }
    let mut subtitle = vec![format!("Période {}", range_label(from, to))];
    if let Some(a) = &view.auxiliary {
        subtitle.push(format!("Auxiliaire {a}"));
    }
    let currency = currency_label(state).await?;
    let table = Table {
        title: titled(
            format!("Grand livre {} {}", view.account, view.account_label),
            provisional,
        ),
        subtitle,
        columns: vec![
            col("Date", 20.0),
            col("Journal", 14.0),
            col("N°", 30.0),
            col("Pièce", 34.0),
            col("Libellé", 75.0),
            col("Auxiliaire", 22.0),
            col("Débit", 26.0),
            col("Crédit", 26.0),
            col("Solde", 28.0),
        ],
        rows,
        totals: Some(vec![
            Cell::Text("Total".into()),
            Cell::Empty,
            Cell::Empty,
            Cell::Empty,
            Cell::Empty,
            Cell::Empty,
            Cell::Money(view.debit_total),
            Cell::Money(view.credit_total),
            Cell::Money(view.closing),
        ]),
        summary: Vec::new(),
        notes: vec![amounts_note(&currency)],
        currency: Some(currency),
        portrait: false,
        header: None,
    };
    Ok(ExportFile {
        bytes: export_service::render(&table, format)?,
        content_type: format.content_type(),
        filename: format!(
            "ledger-{}-{}.{}",
            view.account,
            range_file(from, to),
            format.extension()
        ),
    })
}

/// GET /accounting/balance/export — Excel ou PDF.
pub async fn balance(
    state: &AppState,
    auth: &AuthUser,
    p: BalanceExportParams,
) -> AppResult<ExportFile> {
    let format = format_of(p.format);
    let (from_p, to_p) = (p.from_period.clone(), p.to_period.clone());
    let view = close::balance(
        state,
        auth,
        BalanceParams {
            from_period: p.from_period,
            to_period: p.to_period,
            auxiliaries: p.auxiliaries,
        },
    )
    .await?;
    let (from, to) = range(state, from_p.as_deref(), to_p.as_deref()).await?;
    let provisional = view.provisional;
    let rows = view
        .rows
        .iter()
        .map(|r| {
            vec![
                Cell::Text(r.account.clone()),
                Cell::Text(r.account_label.clone()),
                opt_text(r.auxiliary.as_deref()),
                Cell::Money(r.opening),
                Cell::Money(r.debit),
                Cell::Money(r.credit),
                Cell::Money(r.closing),
            ]
        })
        .collect();
    let t = &view.totals;
    let currency = currency_label(state).await?;
    let table = Table {
        title: titled("Balance générale".into(), provisional),
        subtitle: vec![format!("Période {}", range_label(from, to))],
        columns: vec![
            col("Compte", 22.0),
            col("Intitulé", 90.0),
            col("Auxiliaire", 25.0),
            col("Ouverture", 34.0),
            col("Débit", 34.0),
            col("Crédit", 34.0),
            col("Clôture", 34.0),
        ],
        rows,
        totals: Some(vec![
            Cell::Text("Total".into()),
            Cell::Empty,
            Cell::Empty,
            Cell::Money(t.opening),
            Cell::Money(t.debit),
            Cell::Money(t.credit),
            Cell::Money(t.closing),
        ]),
        summary: Vec::new(),
        notes: vec![amounts_note(&currency)],
        currency: Some(currency),
        portrait: false,
        header: None,
    };
    Ok(ExportFile {
        bytes: export_service::render(&table, format)?,
        content_type: format.content_type(),
        filename: format!("balance-{}.{}", range_file(from, to), format.extension()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dto::accounting::LineView;
    use crate::models::accounting::Journal;
    use chrono::NaiveDate;
    use rust_decimal::Decimal;

    #[test]
    fn csv_escapes_semicolon() {
        let line = LineView {
            account: "701".into(),
            account_label: "Ventes".into(),
            auxiliary: None,
            label: "a;b\"c".into(),
            debit: Decimal::ZERO,
            credit: Decimal::new(12345, 1),
        };
        let e = EntryView {
            journal: Journal::Ve,
            number: Some("VE-2026-000001".into()),
            date: NaiveDate::from_ymd_opt(2026, 11, 3).unwrap_or_default(),
            piece: "P1".into(),
            label: "a;b\"c".into(),
            source_type: "sale".into(),
            source_id: "1".into(),
            depot_code: "D1".into(),
            debit_total: Decimal::ZERO,
            credit_total: Decimal::new(12345, 1),
            lines: vec![line],
        };
        let csv = journal_csv(&[e]);
        assert!(csv.starts_with(&[0xEF, 0xBB, 0xBF]));
        let text = String::from_utf8_lossy(&csv[3..]).to_string();
        assert_eq!(
            text,
            "journal;numero;date;compte;auxiliaire;libelle;piece;debit;credit;depot\r\n\
             VE;VE-2026-000001;2026-11-03;701;;\"a;b\"\"c\";P1;0;1234.5;D1\r\n"
        );
    }

    /// Revue : codes tiers et libellés saisis par le personnel ouverts dans Excel → formules.
    #[test]
    fn csv_neutralizes_formulas() {
        assert_eq!(csv_field("=1+1"), "'=1+1");
        assert_eq!(csv_field("+33 6"), "'+33 6");
        assert_eq!(csv_field("-x"), "'-x");
        assert_eq!(csv_field("@SUM(A1)"), "'@SUM(A1)");
        assert_eq!(csv_field("\tcmd"), "'\tcmd");
        assert_eq!(
            csv_field("=HYPERLINK(\"http://x\";\"ok\")"),
            "\"'=HYPERLINK(\"\"http://x\"\";\"\"ok\"\")\""
        );
        assert_eq!(csv_field("C-12"), "C-12");
        assert_eq!(csv_field(""), "");
    }
}
