//! Commissions vendeurs : % de la marge, calculé à la lecture à partir des ventes, annulations
//! et retours (chacun à sa date, taux à la date de la vente d'origine), versé chaque mois en
//! espèces. Solde dû = Σ commissions des événements antérieurs à la fin du mois − Σ versements.
use chrono::{Datelike, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    dto::{
        commission::{
            CommissionEventView, CommissionList, CommissionRow, CommissionStatement, PayCommission,
            SetCommissionRate,
        },
        common::{money, optional_text},
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{
        commission::{CommissionPayout, CommissionRate, MarginEvent},
        user::Role,
    },
    repositories::{
        audit_repo::{self, AuditEntry},
        commission_repo as repo,
        idempotency_repo::{self, Claim},
        settings_repo, user_repo,
    },
    services::cash_service,
    state::AppState,
};

const MANAGERS: &[Role] = &[Role::Admin, Role::Superuser];
const HUNDRED: Decimal = Decimal::ONE_HUNDRED;

fn user_not_found() -> AppError {
    AppError::NotFound("utilisateur introuvable".into())
}

/// `YYYY-MM` → 1er jour du mois.
pub fn parse_month(month: &str) -> AppResult<NaiveDate> {
    let m = month.trim();
    if m.len() != 7 {
        return Err(AppError::BadRequest("month : format AAAA-MM".into()));
    }
    NaiveDate::parse_from_str(&format!("{m}-01"), "%Y-%m-%d")
        .map_err(|_| AppError::BadRequest("month : format AAAA-MM".into()))
}

fn month_label(first: NaiveDate) -> String {
    format!("{:04}-{:02}", first.year(), first.month())
}

/// Commission exacte d'une marge au taux (%) donné.
pub fn commission(margin: Decimal, rate: Decimal) -> Decimal {
    (margin * rate / HUNDRED).normalize()
}

/// Solde dû positif tronqué aux décimales de la devise, sinon 0.
pub fn payable_amount(due: Decimal, decimals: u32) -> Decimal {
    if due > Decimal::ZERO {
        due.trunc_with_scale(decimals).normalize()
    } else {
        Decimal::ZERO
    }
}

// ------------------------------------ Taux ------------------------------------

/// Admin : taux (% de la marge) à partir de `effective_from` (≥ 1er du mois courant), audité.
pub async fn set_rate(
    state: &AppState,
    auth: &AuthUser,
    user_id: Uuid,
    req: SetCommissionRate,
) -> AppResult<CommissionRate> {
    auth.require_role(&[Role::Admin])?;
    let rate = money::validate("rate", req.rate)?;
    if rate > HUNDRED {
        return Err(AppError::BadRequest("rate : 100 % maximum".into()));
    }
    user_repo::find_by_id(&state.db, user_id)
        .await?
        .ok_or_else(user_not_found)?;
    let mut tx = state.db.begin().await?;
    let today = repo::local_today(&mut tx, &state.business_tz).await?;
    let month_first = today.with_day(1).unwrap_or(today);
    let effective_from = req.effective_from.unwrap_or(today);
    if effective_from < month_first {
        return Err(AppError::BadRequest(format!(
            "effective_from : au plus tôt le {month_first} (les mois terminés sont figés)"
        )));
    }
    let previous = repo::upsert_rate(&mut tx, user_id, rate, effective_from, auth.id()).await?;
    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: None,
            action: "commission.rate",
            entity_type: "user",
            entity_id: Some(user_id.to_string()),
            old_values: previous.map(|r| json!({ "rate": r, "effective_from": effective_from })),
            new_values: Some(json!({ "rate": rate, "effective_from": effective_from })),
            reason: None,
            ip_address: None,
        },
    )
    .await?;
    let rates = repo::rates(&mut tx, user_id).await?;
    tx.commit().await?;
    rates
        .into_iter()
        .find(|r| r.effective_from == effective_from)
        .ok_or_else(|| AppError::Internal("taux perdu".into()))
}

/// Historique des taux : Admin, ou l'utilisateur lui-même.
pub async fn rates(
    state: &AppState,
    auth: &AuthUser,
    user_id: Uuid,
) -> AppResult<Vec<CommissionRate>> {
    if auth.id() != user_id {
        auth.require_role(&[Role::Admin])?;
    }
    let mut conn = state.db.acquire().await?;
    Ok(repo::rates(&mut conn, user_id).await?)
}

// ------------------------------------ Relevés ------------------------------------

struct Period {
    first: NaiveDate,
    start: chrono::DateTime<Utc>,
    end: chrono::DateTime<Utc>,
    finished: bool,
}

async fn period(conn: &mut sqlx::PgConnection, tz: &str, month: &str) -> AppResult<Period> {
    let first = parse_month(month)?;
    let (start, end) = repo::month_bounds(conn, tz, first).await?;
    Ok(Period {
        first,
        start,
        end,
        finished: end <= Utc::now(),
    })
}

/// Lignes de relevé (un vendeur ou tous) : marge et commission du mois, solde dû à la fin du
/// mois (versement de ce mois exclu), versement éventuel.
async fn rows(
    conn: &mut sqlx::PgConnection,
    tz: &str,
    depot_id: Uuid,
    seller_id: Option<Uuid>,
    p: &Period,
    month_events: &[MarginEvent],
) -> AppResult<Vec<CommissionRow>> {
    let weighted = repo::weighted_margin_before(conn, depot_id, seller_id, tz, p.end).await?;
    let paid = repo::payouts_summary(conn, depot_id, seller_id, p.first).await?;
    let payouts = repo::payouts_for_period(conn, depot_id, seller_id, p.first).await?;

    let mut sellers: Vec<Uuid> = month_events.iter().map(|e| e.seller_id).collect();
    sellers.extend(weighted.iter().map(|(s, _)| *s));
    sellers.extend(paid.iter().map(|(s, ..)| *s));
    sellers.extend(seller_id);
    sellers.sort();
    sellers.dedup();
    let names = repo::user_names(conn, &sellers).await?;
    let decimals = u32::from(settings_repo::currency(conn).await?.decimals.unsigned_abs());
    let current = repo::current_rates(conn, tz, &sellers).await?;
    let find = |v: &[(Uuid, Decimal)], s: Uuid| {
        v.iter()
            .find(|(id, _)| *id == s)
            .map_or(Decimal::ZERO, |(_, d)| *d)
    };

    let mut out = Vec::with_capacity(sellers.len());
    for s in sellers {
        let (mut margin, mut month_commission) = (Decimal::ZERO, Decimal::ZERO);
        for e in month_events.iter().filter(|e| e.seller_id == s) {
            margin += e.margin;
            month_commission += commission(e.margin, e.rate);
        }
        let payout: Option<CommissionPayout> = payouts.iter().find(|x| x.seller_id == s).cloned();
        // Solde dû à la fin du mois = commissions jusqu'à fin M − versements des mois < M.
        let (paid_before, last_paid) = paid
            .iter()
            .find(|(id, ..)| *id == s)
            .map_or((Decimal::ZERO, None), |(_, a, l)| (*a, Some(*l)));
        let earned = (find(&weighted, s) / HUNDRED).normalize();
        let due = (earned - paid_before).normalize();
        // Un mois antérieur au dernier versé est couvert par ce versement : plus versable.
        let superseded = last_paid.is_some_and(|l| l > p.first);
        let has_activity = month_events.iter().any(|e| e.seller_id == s);
        if seller_id.is_none() && !has_activity && due.is_zero() && payout.is_none() {
            continue;
        }
        let amount_payable = payable_amount(due, decimals);
        out.push(CommissionRow {
            seller_id: s,
            seller_name: names
                .iter()
                .find(|(id, _)| *id == s)
                .map(|(_, n)| n.clone())
                .unwrap_or_default(),
            current_rate: find(&current, s).normalize(),
            margin: margin.normalize(),
            commission: month_commission.normalize(),
            due,
            amount_payable,
            payable: p.finished
                && payout.is_none()
                && !superseded
                && amount_payable > Decimal::ZERO,
            superseded,
            payout,
        });
    }
    out.sort_by(|a, b| a.seller_name.cmp(&b.seller_name));
    Ok(out)
}

/// Relevé du mois de tous les vendeurs d'un dépôt (Admin/Superuser + accès dépôt).
pub async fn list(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    month: &str,
) -> AppResult<CommissionList> {
    auth.require_role(MANAGERS)?;
    auth.ensure_depot_access(state, depot_id).await?;
    let mut conn = state.db.acquire().await?;
    let tz = &*state.business_tz;
    let p = period(&mut conn, tz, month).await?;
    let events = repo::events(&mut conn, depot_id, None, tz, Some(p.start), p.end).await?;
    let items = rows(&mut conn, tz, depot_id, None, &p, &events).await?;
    Ok(CommissionList {
        depot_id,
        month: month_label(p.first),
        period_start: p.start,
        period_end: p.end,
        items,
    })
}

async fn load_statement(
    conn: &mut sqlx::PgConnection,
    tz: &str,
    depot_id: Uuid,
    seller_id: Uuid,
    p: &Period,
) -> AppResult<CommissionStatement> {
    let events = repo::events(conn, depot_id, Some(seller_id), tz, Some(p.start), p.end).await?;
    let row = rows(conn, tz, depot_id, Some(seller_id), p, &events)
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| AppError::Internal("relevé vide".into()))?;
    Ok(CommissionStatement {
        depot_id,
        month: month_label(p.first),
        period_start: p.start,
        period_end: p.end,
        row,
        events: events
            .into_iter()
            .map(|e| CommissionEventView {
                commission: commission(e.margin, e.rate),
                kind: e.kind,
                at: e.at,
                sale_id: e.sale_id,
                sale_number: e.sale_number,
                document_number: e.document_number,
                margin: e.margin.normalize(),
                rate: e.rate.normalize(),
            })
            .collect(),
    })
}

/// Relevé détaillé d'un vendeur : Admin/Superuser, ou le vendeur lui-même ; accès au dépôt requis.
pub async fn statement(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    seller_id: Uuid,
    month: &str,
) -> AppResult<CommissionStatement> {
    if auth.id() != seller_id {
        auth.require_role(MANAGERS)?;
    }
    auth.ensure_depot_access(state, depot_id).await?;
    user_repo::find_by_id(&state.db, seller_id)
        .await?
        .ok_or_else(user_not_found)?;
    let mut conn = state.db.acquire().await?;
    let tz = &*state.business_tz;
    let p = period(&mut conn, tz, month).await?;
    load_statement(&mut conn, tz, depot_id, seller_id, &p).await
}

// ------------------------------------ Versement ------------------------------------

/// Versement en espèces du solde dû à la fin d'un mois terminé (partie entière), depuis la caisse
/// de l'opérateur. Une transaction, idempotente, auditée ; un versement par vendeur, mois et dépôt.
pub async fn pay(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    seller_id: Uuid,
    req: PayCommission,
) -> AppResult<(bool, Value)> {
    auth.require_role(MANAGERS)?;
    auth.ensure_depot_access(state, depot_id).await?;
    let key = req.idempotency_key.trim();
    if !(8..=100).contains(&key.len()) {
        return Err(AppError::BadRequest(
            "idempotency_key : 8 à 100 caractères".into(),
        ));
    }
    let expected = money::validate("expected_amount", req.expected_amount)?;
    let notes = optional_text("notes", req.notes.as_deref(), 500)?;
    user_repo::find_by_id(&state.db, seller_id)
        .await?
        .ok_or_else(user_not_found)?;
    let tz = &*state.business_tz;

    let request = json!({ "depot_id": depot_id, "seller_id": seller_id, "body": &req });
    let mut tx = state.db.begin().await?;
    match idempotency_repo::claim(&mut tx, auth.id(), key, "commission.payout", &request).await? {
        Claim::New => {}
        Claim::Replay(Some(stored)) => return Ok((false, stored)),
        Claim::Replay(None) => {
            return Err(AppError::Conflict(
                "idempotency_key déjà utilisée pour une autre requête".into(),
            ));
        }
    }
    // Sérialise les versements d'un même vendeur dans un même dépôt.
    repo::lock_seller(&mut tx, depot_id, seller_id).await?;
    let p = period(&mut tx, tz, &req.month).await?;
    if !p.finished {
        return Err(AppError::BadRequest(
            "mois non terminé : versement possible à partir du 1er du mois suivant".into(),
        ));
    }
    let before = load_statement(&mut tx, tz, depot_id, seller_id, &p).await?;
    if before.row.superseded {
        return Err(AppError::Conflict(
            "un mois plus récent a déjà été versé : ce solde y est inclus".into(),
        ));
    }
    if before.row.payout.is_some() {
        return Err(AppError::Conflict(format!(
            "commission de {} déjà versée",
            before.month
        )));
    }
    let amount = before.row.amount_payable;
    if amount <= Decimal::ZERO {
        return Err(AppError::BadRequest("aucune commission à verser".into()));
    }
    if amount != expected {
        return Err(AppError::Conflict(format!(
            "montant à verser {} (affiché {}) : rechargez le relevé",
            amount,
            expected.normalize()
        )));
    }
    let payout_id = Uuid::new_v4();
    let session_id =
        cash_service::record_commission_payout(&mut tx, auth.id(), depot_id, payout_id, amount)
            .await?;
    repo::insert_payout(
        &mut tx,
        repo::NewPayout {
            id: payout_id,
            depot_id,
            seller_id,
            period: p.first,
            amount,
            due_before: before.row.due,
            user_id: auth.id(),
            cash_session_id: session_id,
            notes: notes.as_deref(),
        },
    )
    .await?;
    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: Some(depot_id),
            action: "commission.payout",
            entity_type: "commission_payout",
            entity_id: Some(payout_id.to_string()),
            old_values: None,
            new_values: Some(json!({
                "seller_id": seller_id, "month": before.month, "amount": amount,
                "due_before": before.row.due, "commission": before.row.commission,
            })),
            reason: None,
            ip_address: None,
        },
    )
    .await?;
    let after = load_statement(&mut tx, tz, depot_id, seller_id, &p).await?;
    let response = serde_json::to_value(after)
        .map_err(|e| AppError::Internal(format!("sérialisation relevé : {e}")))?;
    idempotency_repo::store_response(&mut tx, auth.id(), key, &response).await?;
    tx.commit().await?;
    Ok((true, response))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn d(s: &str) -> Decimal {
        Decimal::from_str(s).unwrap_or_default()
    }

    #[test]
    fn exact_commission_and_floor() {
        assert_eq!(commission(d("400"), d("10")), d("40"));
        assert_eq!(commission(d("333.3333"), d("7.5")), d("24.9999975"));
        assert_eq!(commission(d("-500"), d("10")), d("-50"));
        assert_eq!(payable_amount(d("30.9"), 0), d("30"));
        assert_eq!(payable_amount(d("-3"), 0), Decimal::ZERO);
    }

    #[test]
    fn payable_amount_truncates_to_currency_decimals() {
        assert_eq!(payable_amount(d("10.5789"), 2), d("10.57"));
        assert_eq!(payable_amount(d("10.5789"), 0), d("10"));
        assert_eq!(payable_amount(d("-3"), 2), Decimal::ZERO);
    }

    #[test]
    fn month_format() {
        assert_eq!(
            parse_month("2026-11").ok(),
            NaiveDate::from_ymd_opt(2026, 11, 1)
        );
        assert!(parse_month("2026-13").is_err());
        assert!(parse_month("2026-1").is_err());
    }
}
