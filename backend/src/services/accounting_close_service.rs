//! Périodes comptables et clôture mensuelle : écritures numérotées et figées.
//!
//! Un mois ouvert est lu depuis le brouillard (calcul à la lecture) ; un mois clos est lu depuis
//! `journal_entries` / `journal_lines`, recopiés une fois pour toutes à la clôture.

use std::collections::HashMap;

use chrono::{Datelike, Months, NaiveDate};
use rust_decimal::Decimal;
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    dto::accounting::{EntryView, LineView, PeriodView},
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{accounting::DraftEntry, user::Role},
    repositories::{
        accounting_repo::{self as repo, NewJournalEntry},
        audit_repo::{self, AuditEntry},
        commission_repo,
    },
    services::{accounting_service, commission_service},
    state::AppState,
};

/// Intitulé maximal d'un compte du plan (contrainte de `accounting_accounts`).
const LABEL_MAX: usize = 120;

/// Chaque écriture a au moins deux lignes et Σ débit = Σ crédit.
pub fn check_balanced(entries: &[DraftEntry]) -> AppResult<()> {
    for e in entries {
        let debit: Decimal = e.lines.iter().map(|l| l.debit).sum();
        let credit: Decimal = e.lines.iter().map(|l| l.credit).sum();
        if e.lines.len() < 2 || debit != credit {
            return Err(AppError::Conflict(format!(
                "écriture déséquilibrée : {} {}",
                e.source_type, e.source_id
            )));
        }
    }
    Ok(())
}

fn month_label(first: NaiveDate) -> String {
    first.format("%Y-%m").to_string()
}

fn previous_month(first: NaiveDate) -> Option<NaiveDate> {
    first.checked_sub_months(Months::new(1))
}

/// Premier jour du mois courant (fuseau métier).
async fn current_month(conn: &mut PgConnection, tz: &str) -> AppResult<NaiveDate> {
    let today = commission_repo::local_today(conn, tz).await?;
    Ok(today.with_day(1).unwrap_or(today))
}

/// Écritures d'un mois avec leur dépôt : figées si le mois est clos (`provisional` = faux),
/// sinon brouillard.
pub async fn entries_with_depot(
    conn: &mut PgConnection,
    tz: &str,
    first: NaiveDate,
) -> AppResult<(bool, Vec<(Uuid, EntryView)>)> {
    if !repo::is_closed(conn, first).await? {
        let draft = accounting_service::draft(conn, tz, first).await?;
        return Ok((
            true,
            draft
                .into_iter()
                .map(|e| (e.depot_id, EntryView::from(e)))
                .collect(),
        ));
    }
    let mut lines: HashMap<Uuid, Vec<LineView>> = HashMap::new();
    for l in repo::frozen_lines(conn, first).await? {
        lines.entry(l.entry_id).or_default().push(LineView {
            account: l.account_number,
            account_label: l.account_label,
            auxiliary: l.auxiliary,
            label: l.label,
            debit: l.debit,
            credit: l.credit,
        });
    }
    let mut out = Vec::new();
    for e in repo::frozen_entries(conn, first).await? {
        let Some(journal) = crate::models::accounting::Journal::parse(&e.journal) else {
            continue;
        };
        let lines = lines.remove(&e.id).unwrap_or_default();
        out.push((
            e.depot_id,
            EntryView {
                journal,
                number: Some(e.number),
                date: e.entry_date,
                piece: e.piece,
                label: e.label,
                source_type: e.source_type,
                source_id: e.source_id,
                depot_code: e.depot_code,
                debit_total: lines.iter().map(|l| l.debit).sum(),
                credit_total: lines.iter().map(|l| l.credit).sum(),
                lines,
            },
        ));
    }
    Ok((false, out))
}

/// Écritures d'un mois : `(provisional, écritures)`.
pub async fn entries(
    conn: &mut PgConnection,
    tz: &str,
    first: NaiveDate,
) -> AppResult<(bool, Vec<EntryView>)> {
    let (provisional, v) = entries_with_depot(conn, tz, first).await?;
    Ok((provisional, v.into_iter().map(|(_, e)| e).collect()))
}

/// Mois de la première opération au mois courant, du plus récent au plus ancien.
async fn period_range(conn: &mut PgConnection, tz: &str) -> AppResult<Vec<NaiveDate>> {
    let current = current_month(conn, tz).await?;
    let first = repo::first_activity_month(conn, tz)
        .await?
        .filter(|f| *f <= current)
        .unwrap_or(current);
    let mut months = Vec::new();
    let mut m = current;
    while m >= first {
        months.push(m);
        match previous_month(m) {
            Some(p) => m = p,
            None => break,
        }
    }
    Ok(months)
}

/// GET /accounting/periods — Admin.
pub async fn periods(state: &AppState, auth: &AuthUser) -> AppResult<Vec<PeriodView>> {
    auth.require_role(&[Role::Admin])?;
    let mut conn = state.db.acquire().await?;
    let months = period_range(&mut conn, &state.business_tz).await?;
    let closed: HashMap<NaiveDate, _> = repo::closed_periods(&mut conn)
        .await?
        .into_iter()
        .map(|p| (p.period, p))
        .collect();
    Ok(months
        .into_iter()
        .map(|m| match closed.get(&m) {
            Some(p) => PeriodView {
                period: month_label(m),
                status: "closed".into(),
                closed_at: Some(p.closed_at),
                closed_by_name: p.closed_by_name.clone(),
                entry_count: Some(p.entry_count),
            },
            None => PeriodView {
                period: month_label(m),
                status: "open".into(),
                closed_at: None,
                closed_by_name: None,
                entry_count: None,
            },
        })
        .collect())
}

/// POST /accounting/periods/{period}/close — Admin, auditée. Recopie le brouillard numéroté.
pub async fn close(state: &AppState, auth: &AuthUser, period: &str) -> AppResult<PeriodView> {
    auth.require_role(&[Role::Admin])?;
    let first = commission_service::parse_month(period)?;
    let tz = &*state.business_tz;
    let mut tx = state.db.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext('accounting.close'))")
        .execute(&mut *tx)
        .await?;
    if first >= current_month(&mut tx, tz).await? {
        return Err(AppError::BadRequest(
            "period : seul un mois terminé peut être clos".into(),
        ));
    }
    if repo::is_closed(&mut tx, first).await? {
        return Err(AppError::Conflict(format!("{period} : mois déjà clos")));
    }
    if let Some(prev) = previous_month(first)
        && let Some(start) = repo::first_activity_month(&mut tx, tz).await?
        && prev >= start
        && !repo::is_closed(&mut tx, prev).await?
    {
        return Err(AppError::Conflict(format!(
            "{} doit être clos avant {period}",
            month_label(prev)
        )));
    }

    let draft = accounting_service::draft(&mut tx, tz, first).await?;
    check_balanced(&draft)?;
    let debit_total: Decimal = draft
        .iter()
        .flat_map(|e| e.lines.iter())
        .map(|l| l.debit)
        .sum();
    let entry_count = i32::try_from(draft.len())
        .map_err(|_| AppError::BadRequest("mois : trop d'écritures".into()))?;
    let closed_at =
        repo::insert_period(&mut tx, first, auth.id(), entry_count, debit_total).await?;

    let year = first.year();
    let mut seqs: HashMap<&'static str, i32> = HashMap::new();
    let mut accounts: HashMap<String, String> = HashMap::new();
    for e in &draft {
        let journal = e.journal.as_str();
        let seq = match seqs.get_mut(journal) {
            Some(s) => {
                *s += 1;
                *s
            }
            None => {
                let s = repo::max_seq(&mut tx, journal, year).await? + 1;
                seqs.insert(journal, s);
                s
            }
        };
        let number = format!("{journal}-{year}-{seq:06}");
        let id = Uuid::new_v4();
        repo::insert_entry(
            &mut tx,
            NewJournalEntry {
                id,
                period: first,
                journal,
                year,
                seq,
                number: &number,
                entry_date: e.date,
                posted_at: e.at,
                depot_id: e.depot_id,
                depot_code: &e.depot_code,
                piece: &e.piece,
                label: &e.label,
                source_type: &e.source_type,
                source_id: &e.source_id,
            },
        )
        .await?;
        for (i, l) in e.lines.iter().enumerate() {
            let line_no = i32::try_from(i + 1).unwrap_or(i32::MAX);
            repo::insert_line(
                &mut tx,
                id,
                line_no,
                &l.account,
                &l.account_label,
                l.auxiliary.as_deref(),
                &l.label,
                l.debit,
                l.credit,
            )
            .await?;
            accounts
                .entry(l.account.clone())
                .or_insert_with(|| l.account_label.clone());
        }
    }
    // Comptes dérivés (caisses, coffres, banques…) absents du plan : ajoutés avec leur intitulé.
    for (number, label) in &accounts {
        let label: String = label.chars().take(LABEL_MAX).collect();
        let label = if label.trim().is_empty() {
            number.clone()
        } else {
            label
        };
        repo::insert_account(&mut tx, number, &label).await?;
    }
    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: None,
            action: "accounting.close",
            entity_type: "accounting_period",
            entity_id: Some(month_label(first)),
            old_values: None,
            new_values: Some(json!({"entry_count": entry_count, "debit_total": debit_total})),
            reason: None,
            ip_address: None,
        },
    )
    .await?;
    let closed_by_name = repo::user_name(&mut tx, auth.id()).await?;
    tx.commit().await?;
    Ok(PeriodView {
        period: month_label(first),
        status: "closed".into(),
        closed_at: Some(closed_at),
        closed_by_name,
        entry_count: Some(entry_count),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::AppError;
    use crate::models::accounting::{DraftLine, Journal};
    use chrono::{NaiveDate, Utc};
    use rust_decimal::Decimal;
    use uuid::Uuid;

    fn line(debit: i64, credit: i64) -> DraftLine {
        DraftLine {
            account: "411".into(),
            account_label: "Clients".into(),
            auxiliary: None,
            label: "x".into(),
            debit: Decimal::from(debit),
            credit: Decimal::from(credit),
        }
    }

    fn entry(lines: Vec<DraftLine>) -> DraftEntry {
        DraftEntry {
            journal: Journal::Ve,
            at: Utc::now(),
            date: NaiveDate::default(),
            depot_id: Uuid::nil(),
            depot_code: "D1".into(),
            piece: "P".into(),
            label: "x".into(),
            source_type: "sale".into(),
            source_id: "1".into(),
            lines,
        }
    }

    #[test]
    fn close_refuses_unbalanced_draft() {
        let ok = entry(vec![line(100, 0), line(0, 100)]);
        assert!(check_balanced(std::slice::from_ref(&ok)).is_ok());
        let unbalanced = entry(vec![line(100, 0), line(0, 90)]);
        assert!(matches!(
            check_balanced(&[ok.clone(), unbalanced]),
            Err(AppError::Conflict(_))
        ));
        assert!(matches!(
            check_balanced(&[entry(vec![line(100, 0)])]),
            Err(AppError::Conflict(_))
        ));
    }
}
