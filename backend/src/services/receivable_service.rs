//! Échéances clients. Chaque client peut avoir un délai de paiement (jours). Les dettes sont
//! imputées en FIFO : un règlement ou une annulation solde d'abord les dettes les plus anciennes.
//! Une dette non soldée est en retard quand `jour de la dette + délai < aujourd'hui` (fuseau métier).
use chrono::{Duration, NaiveDate};
use rust_decimal::Decimal;
use serde_json::json;
use std::collections::{HashMap, VecDeque};
use uuid::Uuid;

use crate::{
    dto::{
        common::{DEFAULT_LIMIT, MAX_LIMIT, Page},
        receivable::{OverdueParams, PaymentTermRequest, PaymentTermView},
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{
        receivable::{LedgerDayRow, OverdueCustomer},
        user::Role,
    },
    repositories::{
        audit_repo::{self, AuditEntry},
        customer_repo, notification_repo, receivable_repo as repo,
    },
    state::AppState,
};

const MANAGERS: &[Role] = &[Role::Admin, Role::Superuser];
pub const MAX_TERM_DAYS: i64 = 3650;
pub const KIND_OVERDUE: &str = "overdue_receivable";

/// Dettes non soldées après imputation FIFO. `entries` : (jour, montant signé) par ordre
/// chronologique ; montant > 0 = dette, < 0 = règlement ou annulation. Un excédent de règlement
/// (avoir) n'a pas de dette à solder et disparaît.
pub fn unpaid_lots(entries: &[(NaiveDate, Decimal)]) -> Vec<(NaiveDate, Decimal)> {
    let mut lots: VecDeque<(NaiveDate, Decimal)> = VecDeque::new();
    for &(day, amount) in entries {
        if amount > Decimal::ZERO {
            lots.push_back((day, amount));
            continue;
        }
        let mut credit = -amount;
        while credit > Decimal::ZERO {
            let Some(front) = lots.front_mut() else { break };
            if front.1 > credit {
                front.1 -= credit;
                break;
            }
            credit -= front.1;
            lots.pop_front();
        }
    }
    lots.into_iter().collect()
}

/// Montant en retard et date de la dette échue la plus ancienne (`None` si rien n'est échu).
pub fn overdue_of(
    lots: &[(NaiveDate, Decimal)],
    term_days: i64,
    today: NaiveDate,
) -> Option<(Decimal, NaiveDate)> {
    lots.iter()
        .filter(|(day, _)| *day + Duration::days(term_days) < today)
        .fold(None, |acc, &(day, amount)| {
            let (total, oldest) = acc.unwrap_or((Decimal::ZERO, day));
            Some((total + amount, oldest.min(day)))
        })
}

async fn overdue_customers(state: &AppState) -> AppResult<Vec<OverdueCustomer>> {
    let today = repo::today(&state.db, &state.business_tz).await?;
    let rows = repo::ledger_rows(&state.db, &state.business_tz).await?;
    let mut by_customer: HashMap<Uuid, Vec<LedgerDayRow>> = HashMap::new();
    for r in rows {
        by_customer.entry(r.customer_id).or_default().push(r);
    }
    let mut out: Vec<OverdueCustomer> = Vec::new();
    for group in by_customer.into_values() {
        let Some(first) = group.first() else { continue };
        let entries: Vec<(NaiveDate, Decimal)> = group.iter().map(|r| (r.day, r.amount)).collect();
        let lots = unpaid_lots(&entries);
        if let Some((overdue_amount, oldest_overdue_date)) =
            overdue_of(&lots, i64::from(first.payment_term_days), today)
        {
            out.push(OverdueCustomer {
                customer_id: first.customer_id,
                code: first.code.clone(),
                name: first.name.clone(),
                balance: first.balance,
                payment_term_days: i64::from(first.payment_term_days),
                overdue_amount,
                oldest_overdue_date,
            });
        }
    }
    out.sort_by(|a, b| {
        b.overdue_amount
            .cmp(&a.overdue_amount)
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| a.customer_id.cmp(&b.customer_id))
    });
    Ok(out)
}

/// Clients en retard, du plus gros montant échu au plus petit (Admin, Superuser).
pub async fn overdue(
    state: &AppState,
    auth: &AuthUser,
    p: OverdueParams,
) -> AppResult<Page<OverdueCustomer>> {
    auth.require_role(MANAGERS)?;
    let limit = p.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let offset = p.offset.unwrap_or(0).max(0);
    let all = overdue_customers(state).await?;
    let items = all
        .into_iter()
        .skip(usize::try_from(offset).unwrap_or(usize::MAX))
        .take(usize::try_from(limit).unwrap_or(0))
        .collect();
    Ok(Page {
        items,
        limit,
        offset,
    })
}

/// Délai de paiement d'un client (Admin, Superuser) ; `None` = aucun suivi d'échéance.
pub async fn payment_term(
    state: &AppState,
    auth: &AuthUser,
    customer_id: Uuid,
) -> AppResult<PaymentTermView> {
    auth.require_role(MANAGERS)?;
    let mut conn = state.db.acquire().await?;
    if customer_repo::find(&mut conn, customer_id).await?.is_none() {
        return Err(AppError::NotFound("client introuvable".into()));
    }
    let days = repo::current_term(&mut conn, customer_id).await?;
    Ok(PaymentTermView {
        customer_id,
        payment_term_days: days.map(i64::from),
    })
}

/// Pose ou retire le délai de paiement d'un client (Admin, Superuser), audité.
pub async fn set_payment_term(
    state: &AppState,
    auth: &AuthUser,
    customer_id: Uuid,
    req: PaymentTermRequest,
) -> AppResult<PaymentTermView> {
    auth.require_role(MANAGERS)?;
    if let Some(d) = req.payment_term_days
        && !(0..=MAX_TERM_DAYS).contains(&d)
    {
        return Err(AppError::BadRequest(
            "délai de paiement : entre 0 et 3650 jours (null pour aucun)".into(),
        ));
    }
    let mut tx = state.db.begin().await?;
    if customer_repo::find(&mut tx, customer_id).await?.is_none() {
        return Err(AppError::NotFound("client introuvable".into()));
    }
    let old = repo::current_term(&mut tx, customer_id).await?;
    repo::set_term(
        &mut tx,
        customer_id,
        req.payment_term_days.map(|d| d as i32),
    )
    .await?;
    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: None,
            action: "customer.payment_term",
            entity_type: "customer",
            entity_id: Some(customer_id.to_string()),
            old_values: Some(json!({ "payment_term_days": old })),
            new_values: Some(json!({ "payment_term_days": req.payment_term_days })),
            reason: None,
            ip_address: None,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(PaymentTermView {
        customer_id,
        payment_term_days: req.payment_term_days,
    })
}

/// Relance les clients en retard : une notification par client et par jour pour les Admin et
/// Superuser. Idempotent dans la journée. Renvoie le nombre de notifications créées.
pub async fn remind_overdue(state: &AppState) -> AppResult<u64> {
    let mut created = 0;
    for c in overdue_customers(state).await? {
        let message = format!(
            "« {} » ({}) : {} en retard ; échéance la plus ancienne le {}.",
            c.name, c.code, c.overdue_amount, c.oldest_overdue_date
        );
        let mut tx = state.db.begin().await?;
        created += notification_repo::insert_for_managers_once(
            &mut tx,
            KIND_OVERDUE,
            "Relance client",
            &message,
            &format!("/customers/{}", c.customer_id),
            &state.business_tz,
        )
        .await?;
        tx.commit().await?;
    }
    Ok(created)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap_or_default()
    }

    #[test]
    fn payments_settle_oldest_debts_first() {
        let lots = unpaid_lots(&[
            (d(2026, 1, 1), Decimal::from(1000)),
            (d(2026, 2, 1), Decimal::from(500)),
            (d(2026, 3, 1), Decimal::from(-1200)),
        ]);
        assert_eq!(lots, vec![(d(2026, 2, 1), Decimal::from(300))]);
    }

    #[test]
    fn overdue_uses_term_and_oldest_date() {
        let lots = vec![
            (d(2026, 1, 1), Decimal::from(800)),
            (d(2026, 3, 1), Decimal::from(650)),
        ];
        // Délai 30 j, aujourd'hui 2026-03-15 : seule la dette du 1er janvier est échue.
        assert_eq!(
            overdue_of(&lots, 30, d(2026, 3, 15)),
            Some((Decimal::from(800), d(2026, 1, 1)))
        );
        // Aujourd'hui = échéance exacte : pas encore en retard.
        assert_eq!(overdue_of(&lots, 30, d(2026, 1, 31)), None);
    }

    #[test]
    fn credit_without_debt_is_dropped() {
        let lots = unpaid_lots(&[(d(2026, 1, 1), Decimal::from(-100))]);
        assert!(lots.is_empty());
    }
}
