//! Exports PDF / Excel des rapports (mêmes droits et mêmes chiffres que l'API JSON).
use rust_decimal::Decimal;
use uuid::Uuid;

use crate::{
    dto::report::{
        ExportFormatParam, SalesExportParams, SalesGroupBy, SalesReportParams, StockExportParams,
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::user::Role,
    repositories::{depot_repo, stock_repo},
    services::{
        export_service::{self, Cell, Column, ExportFormat, Table},
        report_service,
    },
    state::AppState,
};

/// Fichier prêt à servir.
pub struct ExportFile {
    pub bytes: Vec<u8>,
    pub content_type: &'static str,
    pub filename: String,
}

const MAX_STOCK_ROWS: i64 = 100_000;

fn format_of(p: ExportFormatParam) -> ExportFormat {
    match p {
        ExportFormatParam::Xlsx => ExportFormat::Xlsx,
        ExportFormatParam::Pdf => ExportFormat::Pdf,
    }
}

/// Nom de fichier sûr (ASCII alphanumérique, `-`, `_`).
pub fn safe(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn file(table: &Table, format: ExportFormat, stem: String) -> AppResult<ExportFile> {
    Ok(ExportFile {
        bytes: export_service::render(table, format)?,
        content_type: format.content_type(),
        filename: format!("{}.{}", safe(&stem), format.extension()),
    })
}

async fn depot_label(state: &AppState, depot_id: Uuid) -> AppResult<(String, String)> {
    let mut conn = state.db.acquire().await?;
    let d = depot_repo::find(&mut conn, depot_id)
        .await?
        .ok_or_else(|| AppError::NotFound("dépôt introuvable".into()))?;
    Ok((d.code.clone(), format!("Dépôt {} - {}", d.code, d.name)))
}

fn col(header: &'static str, width_mm: f32) -> Column {
    Column { header, width_mm }
}

pub async fn sales(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    p: SalesExportParams,
) -> AppResult<ExportFile> {
    let format = format_of(p.format);
    let group_by = p.group_by;
    // Droits, période et chiffres : strictement ceux du rapport JSON.
    let report = report_service::sales_report(
        state,
        auth,
        depot_id,
        SalesReportParams {
            group_by,
            from: p.from,
            to: p.to,
            tz: p.tz,
        },
    )
    .await?;
    let (code, depot) = depot_label(state, depot_id).await?;

    let (title, first, slug) = match group_by {
        SalesGroupBy::Day => ("Ventes par jour", col("Jour", 50.0), "jour"),
        SalesGroupBy::Product => ("Ventes par produit", col("Produit", 95.0), "produit"),
        SalesGroupBy::Seller => ("Ventes par vendeur", col("Vendeur", 80.0), "vendeur"),
    };
    let with_qty = group_by == SalesGroupBy::Product;
    let mut columns = vec![first, col("Ventes", 22.0)];
    if with_qty {
        columns.push(col("Quantité (u.)", 30.0));
    }
    columns.extend([
        col("Retours", 35.0),
        col("CA net", 40.0),
        col("Coût", 40.0),
        col("Marge", 40.0),
    ]);

    let mut count: i64 = 0;
    let mut rows = Vec::with_capacity(report.rows.len());
    for r in report.rows {
        count = count
            .checked_add(r.sales_count)
            .ok_or_else(|| AppError::BadRequest("compteur hors limites".into()))?;
        let mut cells = vec![Cell::Text(r.label), Cell::Int(r.sales_count)];
        if with_qty {
            cells.push(r.quantity_base.map_or(Cell::Empty, Cell::Int));
        }
        cells.extend([
            Cell::Money(r.returns),
            Cell::Money(r.revenue),
            Cell::Money(r.cost),
            Cell::Money(r.margin),
        ]);
        rows.push(cells);
    }
    // Total des ventes : significatif par jour / vendeur ; par produit une vente compte
    // dans plusieurs lignes, donc pas de total.
    let mut totals = vec![
        Cell::Text("Total".into()),
        if with_qty {
            Cell::Empty
        } else {
            Cell::Int(count)
        },
    ];
    if with_qty {
        totals.push(Cell::Empty);
    }
    totals.extend([
        Cell::Money(report.totals.returns),
        Cell::Money(report.totals.revenue),
        Cell::Money(report.totals.cost),
        Cell::Money(report.totals.margin),
    ]);

    let period = &report.period;
    let currency = crate::services::settings_service::get(state).await?.label;
    let table = Table {
        title: title.into(),
        subtitle: vec![
            depot,
            format!(
                "Période : du {} au {} (UTC, exclu) - jours en fuseau {}",
                period.from.format("%Y-%m-%d %H:%M"),
                period.to.format("%Y-%m-%d %H:%M"),
                period.tz
            ),
            "Ventes validées ; CA net de remises et des retours de la période (à leur date), hors consigne ; coût net des articles remis en stock.".into(),
        ],
        columns,
        rows,
        totals: Some(totals),
        summary: vec![],
        notes: vec![export_service::amounts_note(&currency)],
        currency: Some(currency),
        portrait: false,
        header: None,
    };
    let stem = format!("ventes-{code}-{slug}-{}", period.from.format("%Y%m%d"));
    file(&table, format, stem)
}

pub async fn stock(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    p: StockExportParams,
) -> AppResult<ExportFile> {
    auth.require_role(&[Role::Admin, Role::Superuser])?;
    auth.ensure_depot_access(state, depot_id).await?;
    let format = format_of(p.format);
    let (code, depot) = depot_label(state, depot_id).await?;
    let items = stock_repo::list_items(
        &state.db,
        depot_id,
        stock_repo::ItemFilter {
            low_only: p.low_only,
            ..Default::default()
        },
        MAX_STOCK_ROWS,
        0,
    )
    .await?;

    let mut value = Decimal::ZERO;
    let mut rows = Vec::with_capacity(items.len());
    for it in items {
        value = value
            .checked_add(it.stock_value)
            .ok_or_else(|| AppError::BadRequest("montant hors limites".into()))?;
        rows.push(vec![
            Cell::Text(it.sku),
            Cell::Text(it.name),
            Cell::Int(it.quantity_base),
            it.min_quantity_base.map_or(Cell::Empty, Cell::Int),
            Cell::Money(it.stock_value),
        ]);
    }
    let now = chrono::Utc::now();
    let currency = crate::services::settings_service::get(state).await?.label;
    let table = Table {
        title: if p.low_only {
            "Stock sous seuil d'alerte"
        } else {
            "État du stock"
        }
        .into(),
        subtitle: vec![
            depot,
            format!("Arrêté au {} (UTC)", now.format("%Y-%m-%d %H:%M")),
            "Quantités en unité de base ; valeur au coût moyen pondéré.".into(),
        ],
        columns: vec![
            col("SKU", 35.0),
            col("Produit", 105.0),
            col("Quantité (u.)", 35.0),
            col("Seuil", 30.0),
            col("Valeur", 45.0),
        ],
        rows,
        totals: Some(vec![
            Cell::Text("Total".into()),
            Cell::Empty,
            Cell::Empty,
            Cell::Empty,
            Cell::Money(value),
        ]),
        summary: vec![],
        notes: vec![export_service::amounts_note(&currency)],
        currency: Some(currency),
        portrait: false,
        header: None,
    };
    file(
        &table,
        format,
        format!("stock-{code}-{}", now.format("%Y%m%d")),
    )
}
