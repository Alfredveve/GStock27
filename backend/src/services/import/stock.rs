//! Import du stock initial d'un dépôt : entrées `opening` valorisées au coût unitaire du
//! conditionnement (`add_stock(.., Valuation::PerPackage)`), pour des produits sans mouvement.

use std::collections::{BTreeMap, HashMap};

use rust_decimal::Decimal;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    dto::import::{ImportSummary, RowError},
    errors::{AppError, AppResult},
    models::{catalog::ProductKind, stock::MovementType},
    repositories::{import_repo, stock_repo},
    services::stock_service::{self, MoveCtx, Valuation},
};

use super::{
    ImportCtx,
    sheet::{self, Column, Row, Sheet},
};

const SKU: Column = Column {
    key: "sku",
    label: "SKU",
    required: true,
    help: "SKU d'un produit existant (catalogue importé au préalable).",
};
const PACKAGING: Column = Column {
    key: "packaging",
    label: "Conditionnement",
    required: true,
    help: "Nom du conditionnement du produit (bouteille, casier…). Plusieurs conditionnements d'un même produit possibles.",
};
const QUANTITY: Column = Column {
    key: "quantity",
    label: "Quantité",
    required: true,
    help: "Nombre entier de conditionnements, supérieur à 0.",
};
const UNIT_COST: Column = Column {
    key: "unit_cost",
    label: "Coût unitaire",
    required: true,
    help: "Coût d'achat d'un conditionnement (≥ 0, 4 décimales au plus) : valeur reprise = quantité × coût.",
};

pub const COLUMNS: &[Column] = &[SKU, PACKAGING, QUANTITY, UNIT_COST];
pub const EXAMPLE: &[&str] = &["BIERE-65", "casier", "10", "14400"];
const REASON: &str = "Reprise du stock";

struct Line {
    line: u32,
    sku: String,
    packaging: String,
    quantity: i64,
    unit_cost: Decimal,
}

fn read_line(row: &Row) -> Result<Line, Vec<RowError>> {
    let mut errors = Vec::new();
    let mut get = |c: &Column| -> Option<String> {
        let v = row.get(c.key).map(str::to_owned);
        if v.is_none() {
            errors.push(RowError::new(
                row.line,
                Some(c.label),
                "REQUIRED",
                "valeur obligatoire",
            ));
        }
        v
    };
    let sku = get(&SKU);
    let packaging = get(&PACKAGING);
    let quantity = get(&QUANTITY);
    let unit_cost = get(&UNIT_COST);
    let quantity = quantity.and_then(|v| {
        sheet::positive_int(&v)
            .map_err(|m| {
                errors.push(RowError::new(
                    row.line,
                    Some(QUANTITY.label),
                    "INVALID_VALUE",
                    m,
                ))
            })
            .ok()
    });
    let unit_cost = unit_cost.and_then(|v| {
        sheet::money(&v)
            .map_err(|m| {
                errors.push(RowError::new(
                    row.line,
                    Some(UNIT_COST.label),
                    "INVALID_VALUE",
                    m,
                ))
            })
            .ok()
    });
    match (sku, packaging, quantity, unit_cost) {
        (Some(sku), Some(packaging), Some(quantity), Some(unit_cost)) if errors.is_empty() => {
            Ok(Line {
                line: row.line,
                sku,
                packaging,
                quantity,
                unit_cost,
            })
        }
        _ => Err(errors),
    }
}

pub async fn process(
    conn: &mut PgConnection,
    ctx: &ImportCtx,
    sheet: &Sheet,
) -> AppResult<(Vec<RowError>, ImportSummary)> {
    let depot_id = ctx.depot()?;
    let mut errors = Vec::new();
    let mut seen: HashMap<(String, String), u32> = HashMap::new();
    // Produit → (conditionnement, ligne) ; ordre par id = ordre des verrous de stock.
    let mut by_product: BTreeMap<Uuid, Vec<(Uuid, Line)>> = BTreeMap::new();
    let mut value = Decimal::ZERO;
    for row in &sheet.rows {
        let l = match read_line(row) {
            Ok(l) => l,
            Err(e) => {
                errors.extend(e);
                continue;
            }
        };
        let key = (l.sku.to_lowercase(), l.packaging.to_lowercase());
        if let Some(prev) = seen.insert(key, l.line) {
            errors.push(RowError::new(
                l.line,
                Some(PACKAGING.label),
                "DUPLICATE_LINE",
                format!("même produit et conditionnement que la ligne {prev}"),
            ));
            continue;
        }
        match import_repo::packaging_by_sku(conn, &l.sku, &l.packaging).await? {
            None => errors.push(RowError::new(
                l.line,
                Some(PACKAGING.label),
                "UNKNOWN_PACKAGING",
                format!(
                    "conditionnement « {} » inconnu pour le SKU {}",
                    l.packaging, l.sku
                ),
            )),
            Some((_, _, kind)) if kind == ProductKind::Service.as_str() => {
                errors.push(RowError::new(
                    l.line,
                    Some(SKU.label),
                    "NOT_STOCKED",
                    "un service n'a pas de stock",
                ));
            }
            Some((pk, product, _)) => {
                value += l
                    .unit_cost
                    .checked_mul(Decimal::from(l.quantity))
                    .ok_or_else(|| AppError::BadRequest("montant trop grand".into()))?;
                by_product.entry(product).or_default().push((pk, l));
            }
        }
    }

    let ids: Vec<Uuid> = by_product
        .values()
        .flat_map(|lines| lines.iter().map(|(pk, _)| *pk))
        .collect();
    let infos: HashMap<Uuid, stock_repo::PackagingInfo> = stock_repo::packaging_infos(conn, &ids)
        .await?
        .into_iter()
        .map(|i| (i.packaging_id, i))
        .collect();
    for (&product, lines) in &by_product {
        stock_repo::lock_item(conn, depot_id, product).await?;
        let not_stocked = lines
            .iter()
            .any(|(pk, _)| infos.get(pk).is_some_and(|i| !i.track_stock));
        let active = import_repo::stock_has_movements(conn, depot_id, product).await?;
        for (_, l) in lines {
            if not_stocked {
                errors.push(RowError::new(
                    l.line,
                    Some(SKU.label),
                    "NOT_STOCKED",
                    "produit non suivi en stock",
                ));
            } else if active {
                errors.push(RowError::new(
                    l.line,
                    Some(SKU.label),
                    "OPENING_ALREADY_SET",
                    "stock déjà repris ou produit déjà mouvementé dans ce dépôt",
                ));
            }
        }
    }

    let summary = ImportSummary {
        created: u32::try_from(by_product.len()).unwrap_or(u32::MAX),
        stock_value: Some(value),
        ..ImportSummary::default()
    };
    if !errors.is_empty() {
        errors.sort_by_key(|e| e.line);
        return Ok((errors, summary));
    }

    let reference = ctx.import_id.to_string();
    let mctx = MoveCtx {
        operation_id: ctx.import_id,
        depot_id,
        user_id: Some(ctx.user_id),
        movement_type: MovementType::Opening,
        reference_type: Some("import"),
        reference_id: Some(&reference),
        reason: Some(REASON),
    };
    for lines in by_product.values() {
        for (pk, l) in lines {
            let info = infos
                .get(pk)
                .ok_or_else(|| AppError::Internal("conditionnement disparu".into()))?;
            stock_service::add_stock(
                conn,
                &mctx,
                info,
                l.quantity,
                Valuation::PerPackage(l.unit_cost),
            )
            .await?;
        }
    }
    Ok((errors, summary))
}
