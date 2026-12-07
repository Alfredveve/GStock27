//! Ventes POS (comptant ou à crédit) : une seule transaction pour numérotation, sorties de stock
//! (déconditionnement compris), lignes, paiements et réponse idempotente.
use chrono::{Datelike, Utc};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use std::collections::HashMap;
use uuid::Uuid;

use crate::{
    dto::{
        common::{DEFAULT_LIMIT, MAX_LIMIT, Page, money, required_text},
        sale::{CancelSale, CreatePayment, CreateSale, SaleListParams, SaleResponse},
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{
        sale::{PaymentMethod, PriceType, Sale},
        stock::MovementType,
        user::Role,
    },
    repositories::{
        audit_repo::{self, AuditEntry},
        idempotency_repo::{self, Claim},
        sale_repo::{self as repo, NewLine, NewSale, SaleFilter, SellablePackaging},
        stock_repo::PackagingInfo,
    },
    services::{
        cash_service, customer_service,
        stock_service::{self, MoveCtx, Valuation},
    },
    state::AppState,
};

const MAX_LINES: usize = 200;
const MAX_LINE_QTY: i64 = 100_000;
const MAX_PAYMENTS: usize = 10;
const DISCOUNTERS: &[Role] = &[Role::Admin, Role::Superuser];
const CANCELLERS: &[Role] = &[Role::Admin, Role::Superuser];

fn overflow() -> AppError {
    AppError::BadRequest("quantité ou montant hors limites".into())
}

/// Montant de ligne = prix × quantité − remise (remise ≤ brut).
pub fn line_total(unit_price: Decimal, quantity: i64, discount: Decimal) -> AppResult<Decimal> {
    let gross = unit_price
        .checked_mul(Decimal::from(quantity))
        .ok_or_else(overflow)?;
    if discount > gross {
        return Err(AppError::BadRequest(
            "remise supérieure au montant de la ligne".into(),
        ));
    }
    Ok(gross - discount)
}

/// Contrôle des paiements : total payé ≥ total ; la monnaie n'est rendue que sur les espèces.
/// Renvoie (payé, monnaie rendue).
pub fn settle(
    total: Decimal,
    payments: &[(PaymentMethod, Decimal)],
) -> AppResult<(Decimal, Decimal)> {
    let mut paid = Decimal::ZERO;
    let mut cash = Decimal::ZERO;
    for (m, a) in payments {
        paid = paid.checked_add(*a).ok_or_else(overflow)?;
        if *m == PaymentMethod::Cash {
            cash = cash.checked_add(*a).ok_or_else(overflow)?;
        }
    }
    if paid < total {
        return Err(AppError::BadRequest(format!(
            "paiement insuffisant : {} payé pour un total de {}",
            paid.normalize(),
            total.normalize()
        )));
    }
    let change = paid - total;
    if change > cash {
        return Err(AppError::BadRequest(
            "trop-perçu : la monnaie ne peut être rendue que sur un paiement en espèces".into(),
        ));
    }
    Ok((paid, change))
}

/// Espèces réellement conservées : Σ paiements espèces − monnaie rendue.
pub fn net_cash(payments: &[(PaymentMethod, Decimal)], change_due: Decimal) -> Decimal {
    payments
        .iter()
        .filter(|(m, _)| *m == PaymentMethod::Cash)
        .map(|(_, a)| *a)
        .sum::<Decimal>()
        - change_due
}

/// Part de la vente portée au compte client.
pub fn credit_total(payments: &[(PaymentMethod, Decimal)]) -> Decimal {
    payments
        .iter()
        .filter(|(m, _)| *m == PaymentMethod::Credit)
        .map(|(_, a)| *a)
        .sum()
}

fn validate_payments(payments: &[CreatePayment]) -> AppResult<Vec<(PaymentMethod, Decimal)>> {
    if payments.len() > MAX_PAYMENTS {
        return Err(AppError::BadRequest(format!(
            "{MAX_PAYMENTS} paiements maximum"
        )));
    }
    payments
        .iter()
        .map(|p| {
            let a = money::validate("payments.amount", p.amount)?;
            if a.is_zero() {
                return Err(AppError::BadRequest("payments.amount doit être > 0".into()));
            }
            Ok((p.method, a))
        })
        .collect()
}

pub async fn create(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    req: CreateSale,
) -> AppResult<(bool, Value)> {
    auth.ensure_depot_access(state, depot_id).await?;

    let key = req.idempotency_key.trim();
    if !(8..=100).contains(&key.len()) {
        return Err(AppError::BadRequest(
            "idempotency_key : 8 à 100 caractères".into(),
        ));
    }
    if req.lines.is_empty() || req.lines.len() > MAX_LINES {
        return Err(AppError::BadRequest(format!(
            "1 à {MAX_LINES} lignes requises"
        )));
    }
    let mut discounts = Vec::with_capacity(req.lines.len());
    for l in &req.lines {
        if !(1..=MAX_LINE_QTY).contains(&l.quantity) {
            return Err(AppError::BadRequest(format!(
                "quantité entre 1 et {MAX_LINE_QTY}"
            )));
        }
        let d = money::validate_opt("discount", l.discount)?.unwrap_or(Decimal::ZERO);
        if !d.is_zero() {
            auth.require_role(DISCOUNTERS)?;
        }
        discounts.push(d);
    }
    let payments = validate_payments(&req.payments)?;
    let credit = credit_total(&payments);
    if credit > Decimal::ZERO && req.customer_id.is_none() {
        return Err(AppError::BadRequest(
            "customer_id obligatoire pour une vente à crédit".into(),
        ));
    }
    let notes = req
        .notes
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .map(|n| n.chars().take(500).collect::<String>());

    let request = json!({ "depot_id": depot_id, "body": &req });
    let mut tx = state.db.begin().await?;
    match idempotency_repo::claim(&mut tx, auth.id(), key, "sale.create", &request).await? {
        Claim::New => {}
        Claim::Replay(Some(stored)) => return Ok((false, stored)),
        Claim::Replay(None) => {
            return Err(AppError::Conflict(
                "idempotency_key déjà utilisée pour une autre requête".into(),
            ));
        }
    }
    stock_service::ensure_active_depot(&mut tx, depot_id).await?;

    // Prix catalogue (aucune saisie libre de prix au POS).
    let ids: Vec<Uuid> = req.lines.iter().map(|l| l.packaging_id).collect();
    let pks: HashMap<Uuid, SellablePackaging> = repo::sellable_packagings(&mut tx, &ids)
        .await?
        .into_iter()
        .map(|p| (p.packaging_id, p))
        .collect();

    struct Priced<'a> {
        line_no: i32,
        pk: &'a SellablePackaging,
        quantity: i64,
        unit_price: Decimal,
        discount: Decimal,
        line_total: Decimal,
    }
    let mut priced = Vec::with_capacity(req.lines.len());
    let (mut subtotal, mut discount_total) = (Decimal::ZERO, Decimal::ZERO);
    for (i, (l, discount)) in req.lines.iter().zip(discounts).enumerate() {
        let pk = pks.get(&l.packaging_id).ok_or_else(|| {
            AppError::BadRequest(format!("conditionnement inconnu : {}", l.packaging_id))
        })?;
        if !pk.is_sellable || !pk.packaging_active || !pk.product_active {
            return Err(AppError::BadRequest(format!(
                "article non vendable : {}",
                pk.name
            )));
        }
        let unit_price = match req.price_type {
            PriceType::Retail => pk.price_retail,
            PriceType::Wholesale => pk.price_wholesale,
        }
        .ok_or_else(|| AppError::BadRequest(format!("prix non défini pour : {}", pk.name)))?;
        let total = line_total(unit_price, l.quantity, discount)?;
        subtotal = subtotal
            .checked_add(total + discount)
            .ok_or_else(overflow)?;
        discount_total = discount_total.checked_add(discount).ok_or_else(overflow)?;
        priced.push(Priced {
            line_no: i32::try_from(i + 1).map_err(|_| overflow())?,
            pk,
            quantity: l.quantity,
            unit_price,
            discount,
            line_total: total,
        });
    }
    let total = subtotal - discount_total;
    let (paid_total, change_due) = settle(total, &payments)?;
    let net_cash = net_cash(&payments, change_due);

    let period = Utc::now().year();
    let seq = repo::next_number(&mut tx, depot_id, "sale", period).await?;
    let number = format!(
        "{}-V{period}-{seq:06}",
        repo::depot_code(&mut tx, depot_id).await?
    );
    let operation_id = Uuid::new_v4();
    let sale_id = repo::insert_sale(
        &mut tx,
        NewSale {
            depot_id,
            number: &number,
            seller_id: auth.id(),
            price_type: req.price_type.as_str(),
            subtotal,
            discount_total,
            total,
            paid_total,
            change_due,
            stock_operation_id: operation_id,
            notes: notes.as_deref(),
            customer_id: req.customer_id,
        },
    )
    .await?;

    // Sorties de stock par produit (ordre déterministe → pas d'interblocage entre POS).
    let sale_ref = sale_id.to_string();
    let ctx = MoveCtx {
        operation_id,
        depot_id,
        user_id: Some(auth.id()),
        movement_type: MovementType::Sale,
        reference_type: Some("sale"),
        reference_id: Some(&sale_ref),
        reason: None,
    };
    let mut order: Vec<&Priced> = priced.iter().collect();
    order.sort_by_key(|p| (p.pk.product_id, p.line_no));
    let mut cost_total = Decimal::ZERO;
    for p in order {
        let factor = i64::from(p.pk.units_per_package);
        let cost_amount = if p.pk.track_stock {
            let info = PackagingInfo {
                packaging_id: p.pk.packaging_id,
                product_id: p.pk.product_id,
                units_per_package: p.pk.units_per_package,
                packaging_active: p.pk.packaging_active,
                track_stock: true,
                product_active: p.pk.product_active,
            };
            let ms = stock_service::remove_stock(&mut tx, &ctx, &info, p.quantity).await?;
            -ms.iter().map(|m| m.value_delta).sum::<Decimal>()
        } else {
            Decimal::ZERO // service : pas de stock, pas de coût
        };
        cost_total = cost_total.checked_add(cost_amount).ok_or_else(overflow)?;
        repo::insert_line(
            &mut tx,
            NewLine {
                sale_id,
                line_no: p.line_no,
                product_id: p.pk.product_id,
                packaging_id: p.pk.packaging_id,
                quantity: p.quantity,
                quantity_base: p.quantity.checked_mul(factor).ok_or_else(overflow)?,
                unit_price: p.unit_price,
                discount: p.discount,
                line_total: p.line_total,
                cost_amount,
            },
        )
        .await?;
    }
    repo::set_cost_total(&mut tx, sale_id, cost_total).await?;
    // Ordre des verrous : stock → client → caisse (identique à l'annulation et aux règlements).
    if let Some(customer_id) = req.customer_id {
        let customer = customer_service::lock_for_sale(&mut tx, customer_id).await?;
        if credit > Decimal::ZERO {
            customer_service::charge_sale(&mut tx, &customer, depot_id, sale_id, auth.id(), credit)
                .await?;
        }
    }
    // Espèces nettes (payé en espèces − monnaie rendue) : session de caisse du vendeur obligatoire.
    if net_cash > Decimal::ZERO {
        let session =
            cash_service::record_sale(&mut tx, auth.id(), depot_id, sale_id, net_cash).await?;
        repo::set_cash_session(&mut tx, sale_id, session).await?;
    }
    for (p, (method, amount)) in req.payments.iter().zip(&payments) {
        let reference = p
            .reference
            .as_deref()
            .map(str::trim)
            .filter(|r| !r.is_empty());
        repo::insert_payment(&mut tx, sale_id, method.as_str(), *amount, reference).await?;
    }

    let response = serde_json::to_value(load(&mut tx, sale_id).await?)
        .map_err(|e| AppError::Internal(format!("sérialisation vente : {e}")))?;
    idempotency_repo::store_response(&mut tx, auth.id(), key, &response).await?;
    tx.commit().await?;
    Ok((true, response))
}

/// Annulation : remet en stock chaque ligne stockée dans son conditionnement d'origine,
/// valorisée à son coût d'origine exact (`cost_amount`), et journalise l'action.
/// Espèces remboursées depuis la caisse de l'annulateur ; part à crédit recréditée au client.
pub async fn cancel(
    state: &AppState,
    auth: &AuthUser,
    id: Uuid,
    req: CancelSale,
) -> AppResult<SaleResponse> {
    auth.require_role(CANCELLERS)?;
    let reason = required_text("reason", &req.reason, 500)?;

    let mut tx = state.db.begin().await?;
    let not_found = || AppError::NotFound("vente introuvable".into());
    let (depot_id, status) = repo::lock(&mut tx, id).await?.ok_or_else(not_found)?;
    auth.ensure_depot_access(state, depot_id)
        .await
        .map_err(|_| not_found())?;
    if status == "cancelled" {
        return Err(AppError::Conflict("vente déjà annulée".into()));
    }

    let before = load(&mut tx, id).await?;
    let sale_ref = id.to_string();
    let ctx = MoveCtx {
        operation_id: Uuid::new_v4(),
        depot_id,
        user_id: Some(auth.id()),
        movement_type: MovementType::SaleCancel,
        reference_type: Some("sale"),
        reference_id: Some(&sale_ref),
        reason: Some(&reason),
    };
    // Lignes de services : pas de mouvement (aucune sortie à l'origine).
    let stocked: Vec<Uuid> = sqlx::query_scalar(
        "SELECT DISTINCT product_id FROM stock_movements \
         WHERE reference_type = 'sale' AND reference_id = $1 AND movement_type = 'sale'",
    )
    .bind(&sale_ref)
    .fetch_all(&mut *tx)
    .await?;
    let mut lines: Vec<_> = before
        .lines
        .iter()
        .filter(|l| stocked.contains(&l.product_id))
        .collect();
    lines.sort_by_key(|l| (l.product_id, l.line_no));
    for l in lines {
        let units = l
            .quantity_base
            .checked_div(l.quantity)
            .and_then(|u| i32::try_from(u).ok())
            .ok_or_else(|| AppError::Internal("facteur de ligne invalide".into()))?;
        // Pas de contrôle « actif » : un conditionnement désactivé depuis doit pouvoir revenir.
        let pk = PackagingInfo {
            packaging_id: l.packaging_id,
            product_id: l.product_id,
            units_per_package: units,
            packaging_active: true,
            track_stock: true,
            product_active: true,
        };
        stock_service::add_stock(
            &mut tx,
            &ctx,
            &pk,
            l.quantity,
            Valuation::Total(l.cost_amount),
        )
        .await?;
    }

    // Remboursement des espèces nettes depuis la session ouverte de la personne qui annule.
    // Les paiements non-espèces (mobile money, carte, virement) se remboursent hors caisse.
    let cash_paid: Vec<(PaymentMethod, Decimal)> = before
        .payments
        .iter()
        .filter(|p| p.method == PaymentMethod::Cash.as_str())
        .map(|p| (PaymentMethod::Cash, p.amount))
        .collect();
    let credit = before
        .payments
        .iter()
        .filter(|p| p.method == PaymentMethod::Credit.as_str())
        .map(|p| p.amount)
        .sum::<Decimal>();
    if let Some(customer_id) = before.sale.customer_id
        && credit > Decimal::ZERO
    {
        customer_service::reverse_sale(
            &mut tx,
            customer_id,
            depot_id,
            id,
            auth.id(),
            credit,
            &reason,
        )
        .await?;
    }
    let refund = net_cash(&cash_paid, before.sale.change_due);
    if refund > Decimal::ZERO {
        cash_service::record_refund(&mut tx, auth.id(), depot_id, id, refund, &reason).await?;
    }

    repo::mark_cancelled(&mut tx, id, auth.id(), &reason).await?;
    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: Some(depot_id),
            action: "sale.cancel",
            entity_type: "sale",
            entity_id: Some(sale_ref.clone()),
            old_values: Some(json!({
                "status": before.sale.status, "number": before.sale.number,
                "total": before.sale.total, "cost_total": before.sale.cost_total,
                "payments": before.payments,
            })),
            new_values: Some(
                json!({ "status": "cancelled", "stock_operation_id": ctx.operation_id }),
            ),
            reason: Some(&reason),
            ip_address: None,
        },
    )
    .await?;
    let after = load(&mut tx, id).await?;
    tx.commit().await?;
    Ok(after)
}

async fn load(conn: &mut sqlx::PgConnection, id: Uuid) -> AppResult<SaleResponse> {
    let sale = repo::find(conn, id)
        .await?
        .ok_or_else(|| AppError::NotFound("vente introuvable".into()))?;
    Ok(SaleResponse {
        lines: repo::lines(conn, id).await?,
        payments: repo::payments(conn, id).await?,
        sale,
    })
}

pub async fn get(state: &AppState, auth: &AuthUser, id: Uuid) -> AppResult<SaleResponse> {
    let mut conn = state.db.acquire().await?;
    let resp = load(&mut conn, id).await?;
    drop(conn);
    // 404 plutôt que 403 : ne pas révéler l'existence d'une vente d'un autre dépôt.
    auth.ensure_depot_access(state, resp.sale.depot_id)
        .await
        .map_err(|_| AppError::NotFound("vente introuvable".into()))?;
    Ok(resp)
}

pub async fn list(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    p: SaleListParams,
) -> AppResult<Page<Sale>> {
    auth.ensure_depot_access(state, depot_id).await?;
    let limit = p.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let offset = p.offset.unwrap_or(0).max(0);
    let items = repo::list(
        &state.db,
        SaleFilter {
            depot_id,
            from: p.from,
            to: p.to,
            seller_id: p.seller_id,
            limit,
            offset,
        },
    )
    .await?;
    Ok(Page {
        items,
        limit,
        offset,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn d(s: &str) -> Decimal {
        Decimal::from_str(s).unwrap_or_default()
    }

    #[test]
    fn line_total_with_discount() -> AppResult<()> {
        assert_eq!(line_total(d("650"), 3, d("50"))?, d("1900"));
        assert_eq!(
            line_total(d("0.1"), 3, Decimal::ZERO)?,
            d("0.3"),
            "exact, pas de flottant"
        );
        assert!(line_total(d("650"), 1, d("651")).is_err());
        Ok(())
    }

    #[test]
    fn settle_payments() -> AppResult<()> {
        use PaymentMethod::*;
        assert_eq!(
            settle(d("1900"), &[(Cash, d("2000"))])?,
            (d("2000"), d("100"))
        );
        assert_eq!(
            settle(d("1900"), &[(MobileMoney, d("1000")), (Cash, d("1000"))])?,
            (d("2000"), d("100"))
        );
        assert!(
            settle(d("1900"), &[(Cash, d("1000"))]).is_err(),
            "insuffisant"
        );
        assert!(
            settle(d("1900"), &[(Card, d("2000"))]).is_err(),
            "monnaie sur carte"
        );
        assert!(
            settle(d("1900"), &[(Card, d("1950")), (Cash, d("10"))]).is_err(),
            "monnaie > espèces"
        );
        Ok(())
    }
}
