//! Retours partiels de vente : une transaction (idempotence → numéro → remise en stock au coût
//! d'origine → avoir client ou espèces → audit). Ordre des verrous : vente → stock → client → caisse.
use chrono::{Datelike, Utc};
use rust_decimal::{Decimal, RoundingStrategy};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

use crate::{
    dto::{
        common::required_text,
        sale_return::{CreateSaleReturn, RefundMethod, SaleReturnResponse},
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{stock::MovementType, user::Role},
    repositories::{
        audit_repo::{self, AuditEntry},
        idempotency_repo::{self, Claim},
        invoice_repo, sale_repo,
        sale_return_repo::{self as repo, NewReturn, NewReturnLine, ReturnableLine},
        stock_repo::PackagingInfo,
    },
    services::{
        cash_service,
        credit_note_service::{self, ReturnInfo, ReturnedLine},
        customer_service,
        stock_service::{self, MoveCtx, Valuation},
    },
    state::AppState,
};

const RETURNERS: &[Role] = &[Role::Admin, Role::Superuser];
const MAX_LINES: usize = 200;
/// Échelle des montants partiels (le dernier retour d'une ligne prend le reliquat exact).
const MONEY_DP: u32 = 4;

fn overflow() -> AppError {
    AppError::BadRequest("quantité ou montant hors limites".into())
}

/// Part de `total` pour `q` unités sur `quantity`, `already` ayant déjà été attribué.
/// Retour qui solde la ligne → reliquat exact ; sinon prorata arrondi à 4 décimales,
/// borné au reliquat (la somme des parts ne dépasse jamais `total`).
pub fn share(
    total: Decimal,
    already: Decimal,
    quantity: i64,
    returned_before: i64,
    q: i64,
) -> AppResult<Decimal> {
    let left = total
        .checked_sub(already)
        .ok_or_else(overflow)?
        .max(Decimal::ZERO);
    if returned_before.checked_add(q).ok_or_else(overflow)? == quantity {
        return Ok(left);
    }
    let part = total
        .checked_mul(Decimal::from(q))
        .and_then(|v| v.checked_div(Decimal::from(quantity)))
        .ok_or_else(overflow)?
        .round_dp_with_strategy(MONEY_DP, RoundingStrategy::MidpointAwayFromZero);
    Ok(part.min(left))
}

struct Planned<'a> {
    line: &'a ReturnableLine,
    quantity: i64,
    quantity_base: i64,
    restock: bool,
    refund: Decimal,
    cost: Decimal,
}

pub async fn create(
    state: &AppState,
    auth: &AuthUser,
    sale_id: Uuid,
    req: CreateSaleReturn,
) -> AppResult<(bool, Value)> {
    auth.require_role(RETURNERS)?;
    let key = req.idempotency_key.trim();
    if !(8..=100).contains(&key.len()) {
        return Err(AppError::BadRequest(
            "idempotency_key : 8 à 100 caractères".into(),
        ));
    }
    let reason = required_text("reason", &req.reason, 500)?;
    if req.lines.is_empty() || req.lines.len() > MAX_LINES {
        return Err(AppError::BadRequest(format!("1 à {MAX_LINES} lignes")));
    }
    let mut seen = HashSet::new();
    for l in &req.lines {
        if !seen.insert(l.sale_line_id) {
            return Err(AppError::BadRequest("ligne de vente en double".into()));
        }
        if l.quantity <= 0 {
            return Err(AppError::BadRequest(
                "quantité retournée > 0 requise".into(),
            ));
        }
    }

    let request = json!({ "sale_id": sale_id, "body": &req });
    let mut tx = state.db.begin().await?;
    match idempotency_repo::claim(&mut tx, auth.id(), key, "sale.return", &request).await? {
        Claim::New => {}
        Claim::Replay(Some(stored)) => return Ok((false, stored)),
        Claim::Replay(None) => {
            return Err(AppError::Conflict(
                "idempotency_key déjà utilisée pour une autre requête".into(),
            ));
        }
    }
    let not_found = || AppError::NotFound("vente introuvable".into());
    let (depot_id, status) = sale_repo::lock(&mut tx, sale_id)
        .await?
        .ok_or_else(not_found)?;
    auth.ensure_depot_access(state, depot_id)
        .await
        .map_err(|_| not_found())?;
    if status != "completed" {
        return Err(AppError::Conflict(
            "vente annulée : retour impossible".into(),
        ));
    }
    stock_service::ensure_active_depot(&mut tx, depot_id).await?;
    let sale = sale_repo::find(&mut tx, sale_id)
        .await?
        .ok_or_else(not_found)?;
    // Passage : pas de compte, donc pas de remboursement à crédit.
    let account_customer = sale.customer_id.filter(|_| !sale.walk_in);
    if req.refund_method == RefundMethod::Credit && account_customer.is_none() {
        return Err(AppError::BadRequest(
            "remboursement au compte : la vente n'a pas de client".into(),
        ));
    }

    let sale_lines = repo::returnable_lines(&mut tx, sale_id).await?;
    let by_id: HashMap<Uuid, &ReturnableLine> = sale_lines.iter().map(|l| (l.id, l)).collect();
    let stocked = repo::stocked_products(&mut tx, sale_id).await?;
    let mut plan = Vec::with_capacity(req.lines.len());
    for l in &req.lines {
        let line = by_id
            .get(&l.sale_line_id)
            .copied()
            .ok_or_else(|| AppError::BadRequest("ligne étrangère à cette vente".into()))?;
        let remaining = line.quantity - line.returned_quantity;
        if l.quantity > remaining {
            return Err(AppError::BadRequest(format!(
                "ligne {} : {remaining} retournable(s) au plus",
                line.line_no
            )));
        }
        let units = line
            .quantity_base
            .checked_div(line.quantity)
            .ok_or_else(|| AppError::Internal("facteur de ligne invalide".into()))?;
        plan.push(Planned {
            line,
            quantity: l.quantity,
            quantity_base: units.checked_mul(l.quantity).ok_or_else(overflow)?,
            // Service (aucune sortie à l'origine) : jamais de remise en stock.
            restock: l.restock && stocked.contains(&line.product_id),
            refund: share(
                line.line_total,
                line.refunded,
                line.quantity,
                line.returned_quantity,
                l.quantity,
            )?,
            cost: share(
                line.cost_amount,
                line.cost_returned,
                line.quantity,
                line.returned_quantity,
                l.quantity,
            )?,
        });
    }
    plan.sort_by_key(|p| p.line.line_no);
    let refund_total = plan
        .iter()
        .try_fold(Decimal::ZERO, |a, p| a.checked_add(p.refund))
        .ok_or_else(overflow)?;
    let cost_total = plan
        .iter()
        .try_fold(Decimal::ZERO, |a, p| a.checked_add(p.cost))
        .ok_or_else(overflow)?;

    let period = Utc::now().year();
    let seq = sale_repo::next_number(&mut tx, depot_id, "sale_return", period).await?;
    let number = format!(
        "{}-R{period}-{seq:06}",
        sale_repo::depot_code(&mut tx, depot_id).await?
    );
    let operation_id = Uuid::new_v4();
    let return_id = repo::insert(
        &mut tx,
        NewReturn {
            sale_id,
            depot_id,
            number: &number,
            user_id: auth.id(),
            reason: &reason,
            refund_method: req.refund_method.as_str(),
            refund_total,
            cost_total,
            stock_operation_id: operation_id,
        },
    )
    .await?;
    for p in &plan {
        repo::insert_line(
            &mut tx,
            NewReturnLine {
                return_id,
                sale_line_id: p.line.id,
                line_no: p.line.line_no,
                product_id: p.line.product_id,
                packaging_id: p.line.packaging_id,
                quantity: p.quantity,
                quantity_base: p.quantity_base,
                restocked: p.restock,
                refund_amount: p.refund,
                cost_amount: p.cost,
            },
        )
        .await?;
    }

    // Vente facturée : avoir figé, numéroté sans trou, dans la même transaction.
    let credit_note = match invoice_repo::id_for_sale(&mut tx, sale_id).await? {
        Some(invoice_id) => {
            let returned: Vec<ReturnedLine> = plan
                .iter()
                .map(|p| ReturnedLine {
                    line_no: p.line.line_no,
                    quantity: p.quantity,
                    amount: p.refund,
                })
                .collect();
            Some(
                credit_note_service::issue_for_return(
                    &mut tx,
                    invoice_id,
                    ReturnInfo {
                        depot_id,
                        sale_return_id: return_id,
                        return_number: &number,
                        reason: &reason,
                        refund_method: req.refund_method.as_str(),
                        total: refund_total,
                        issued_by: auth.id(),
                    },
                    &returned,
                )
                .await?,
            )
        }
        None => None,
    };

    // Stock : par produit trié, au coût d'origine exact, dans le conditionnement vendu.
    let ret_ref = return_id.to_string();
    let ctx = MoveCtx {
        operation_id,
        depot_id,
        user_id: Some(auth.id()),
        movement_type: MovementType::SaleReturn,
        reference_type: Some("sale_return"),
        reference_id: Some(&ret_ref),
        reason: Some(&reason),
    };
    let mut restock: Vec<&Planned> = plan.iter().filter(|p| p.restock).collect();
    restock.sort_by_key(|p| (p.line.product_id, p.line.line_no));
    for p in restock {
        let units = i32::try_from(p.quantity_base / p.quantity)
            .map_err(|_| AppError::Internal("facteur de ligne invalide".into()))?;
        // Pas de contrôle « actif » : un conditionnement désactivé depuis doit pouvoir revenir.
        let pk = PackagingInfo {
            packaging_id: p.line.packaging_id,
            product_id: p.line.product_id,
            units_per_package: units,
            packaging_active: true,
            track_stock: true,
            product_active: true,
        };
        stock_service::add_stock(&mut tx, &ctx, &pk, p.quantity, Valuation::Total(p.cost)).await?;
    }

    // Remboursement : client → caisse (ordre des verrous).
    if refund_total > Decimal::ZERO {
        match (req.refund_method, account_customer) {
            (RefundMethod::Credit, Some(customer_id)) => {
                customer_service::credit_sale_return(
                    &mut tx,
                    customer_id,
                    depot_id,
                    sale_id,
                    auth.id(),
                    refund_total,
                    &reason,
                )
                .await?;
            }
            (RefundMethod::Cash, _) => {
                cash_service::record_refund(
                    &mut tx,
                    auth.id(),
                    depot_id,
                    sale_id,
                    refund_total,
                    &reason,
                )
                .await?;
            }
            _ => {}
        }
    }

    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: Some(depot_id),
            action: "sale.return",
            entity_type: "sale",
            entity_id: Some(sale_id.to_string()),
            old_values: None,
            new_values: Some(json!({
                "return_id": return_id, "number": number, "sale_number": sale.number,
                "refund_method": req.refund_method.as_str(), "refund_total": refund_total,
                "cost_total": cost_total,
                "credit_note_number": credit_note.map(|(_, n)| n),
                "lines": plan.iter().map(|p| json!({
                    "line_no": p.line.line_no, "quantity": p.quantity, "restocked": p.restock,
                    "refund_amount": p.refund,
                })).collect::<Vec<_>>(),
            })),
            reason: Some(&reason),
            ip_address: None,
        },
    )
    .await?;

    let response = serde_json::to_value(load(&mut tx, return_id).await?)
        .map_err(|e| AppError::Internal(e.to_string()))?;
    idempotency_repo::store_response(&mut tx, auth.id(), key, &response).await?;
    tx.commit().await?;
    Ok((true, response))
}

async fn load(conn: &mut sqlx::PgConnection, id: Uuid) -> AppResult<SaleReturnResponse> {
    let header = repo::find(conn, id)
        .await?
        .ok_or_else(|| AppError::NotFound("retour introuvable".into()))?;
    Ok(SaleReturnResponse {
        lines: repo::lines(conn, id).await?,
        header,
    })
}

/// Retours d'une vente (plus anciens d'abord), avec leurs lignes.
pub async fn list(
    state: &AppState,
    auth: &AuthUser,
    sale_id: Uuid,
) -> AppResult<Vec<SaleReturnResponse>> {
    let mut conn = state.db.acquire().await?;
    let not_found = || AppError::NotFound("vente introuvable".into());
    let sale = sale_repo::find(&mut conn, sale_id)
        .await?
        .ok_or_else(not_found)?;
    auth.ensure_depot_access(state, sale.depot_id)
        .await
        .map_err(|_| not_found())?;
    let mut out = Vec::new();
    for header in repo::list_for_sale(&mut conn, sale_id).await? {
        out.push(SaleReturnResponse {
            lines: repo::lines(&mut conn, header.id).await?,
            header,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn d(s: &str) -> Decimal {
        Decimal::from_str(s).unwrap_or_default()
    }

    #[test]
    fn shares_sum_exactly_to_the_line() {
        // 1000 sur 3 unités retournées une par une : 333.3333 + 333.3333 + reliquat 333.3334.
        let a = share(d("1000"), d("0"), 3, 0, 1).unwrap_or_default();
        let b = share(d("1000"), a, 3, 1, 1).unwrap_or_default();
        let c = share(d("1000"), a + b, 3, 2, 1).unwrap_or_default();
        assert_eq!((a, b, c), (d("333.3333"), d("333.3333"), d("333.3334")));
        assert_eq!(a + b + c, d("1000"));
        // Retour complet en une fois : montant exact.
        assert_eq!(
            share(d("5600"), d("0"), 2, 0, 2).unwrap_or_default(),
            d("5600")
        );
        // Prorata exact quand il tombe juste.
        assert_eq!(
            share(d("4200"), d("0"), 2, 0, 1).unwrap_or_default(),
            d("2100")
        );
    }
}
