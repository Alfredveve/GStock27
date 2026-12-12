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
    dto::accounting::{
        BalanceParams, BalanceRow, BalanceTotals, BalanceView, ChecksParams, ChecksView, EntryView,
        LedgerLineView, LedgerParams, LedgerView, LineView, PartyMismatchView, PeriodView,
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{
        accounting::{AccountRole, DraftEntry},
        user::Role,
    },
    repositories::{
        accounting_repo::{self as repo, NewJournalEntry},
        audit_repo::{self, AuditEntry},
        commission_repo,
    },
    services::{
        accounting_chart::{Chart, is_valid_number},
        accounting_service, commission_service,
    },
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

// ─── Grand livre, balance, points à vérifier ────────────────────────────────────────────────

/// Plage `[from, to]` de mois (défaut : mois courant) ; mois futur ou `from > to` refusés.
pub async fn resolve_range(
    conn: &mut PgConnection,
    tz: &str,
    from: Option<&str>,
    to: Option<&str>,
) -> AppResult<(NaiveDate, NaiveDate)> {
    let from = accounting_service::resolve_period(conn, tz, from).await?;
    let to = accounting_service::resolve_period(conn, tz, to).await?;
    if from > to {
        return Err(AppError::BadRequest(
            "from_period postérieur à to_period".into(),
        ));
    }
    Ok((from, to))
}

/// Vrai si un mois de `[from, to]` n'est pas clos (écritures provisoires).
pub async fn any_open(conn: &mut PgConnection, from: NaiveDate, to: NaiveDate) -> AppResult<bool> {
    for m in months(from, to) {
        if !repo::is_closed(conn, m).await? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Mois de `from` à `to` inclus, dans l'ordre chronologique.
fn months(from: NaiveDate, to: NaiveDate) -> Vec<NaiveDate> {
    let mut out = Vec::new();
    let mut m = from;
    while m <= to {
        out.push(m);
        match m.checked_add_months(Months::new(1)) {
            Some(n) => m = n,
            None => break,
        }
    }
    out
}

/// Écritures des mois antérieurs à `from` (depuis la première activité) puis de la plage.
async fn range_entries(
    conn: &mut PgConnection,
    tz: &str,
    from: NaiveDate,
    to: NaiveDate,
) -> AppResult<(Vec<EntryView>, Vec<EntryView>)> {
    let mut before = Vec::new();
    if let Some(start) = repo::first_activity_month(conn, tz).await?
        && let Some(last) = previous_month(from)
        && start <= last
    {
        for m in months(start, last) {
            before.extend(entries(conn, tz, m).await?.1);
        }
    }
    let mut within = Vec::new();
    for m in months(from, to) {
        within.extend(entries(conn, tz, m).await?.1);
    }
    Ok((before, within))
}

/// GET /accounting/ledger — Admin.
pub async fn ledger(state: &AppState, auth: &AuthUser, p: LedgerParams) -> AppResult<LedgerView> {
    auth.require_role(&[Role::Admin])?;
    let account = p
        .account
        .as_deref()
        .map(str::trim)
        .filter(|a| !a.is_empty())
        .ok_or_else(|| AppError::BadRequest("account : requis".into()))?
        .to_string();
    // Repris tel quel dans le nom de fichier de l'export (`Content-Disposition`).
    if !is_valid_number(&account) {
        return Err(AppError::BadRequest(
            "account : numéro de compte de 2 à 12 chiffres".into(),
        ));
    }
    let aux = p
        .auxiliary
        .as_deref()
        .map(str::trim)
        .filter(|a| !a.is_empty());
    let tz = &*state.business_tz;
    let mut conn = state.db.acquire().await?;
    let (from, to) = resolve_range(
        &mut conn,
        tz,
        p.from_period.as_deref(),
        p.to_period.as_deref(),
    )
    .await?;
    let (before, within) = range_entries(&mut conn, tz, from, to).await?;
    let matches = |l: &LineView| {
        l.account == account && aux.is_none_or(|a| l.auxiliary.as_deref() == Some(a))
    };
    let mut label = None;
    let opening: Decimal = before
        .iter()
        .flat_map(|e| e.lines.iter())
        .filter(|l| matches(l))
        .inspect(|l| label = Some(l.account_label.clone()))
        .map(|l| l.debit - l.credit)
        .sum();
    let mut balance = opening;
    let (mut debit_total, mut credit_total) = (Decimal::ZERO, Decimal::ZERO);
    let mut lines = Vec::new();
    for e in &within {
        for l in e.lines.iter().filter(|l| matches(l)) {
            label = Some(l.account_label.clone());
            balance += l.debit - l.credit;
            debit_total += l.debit;
            credit_total += l.credit;
            lines.push(LedgerLineView {
                date: e.date,
                journal: e.journal,
                number: e.number.clone(),
                piece: e.piece.clone(),
                label: l.label.clone(),
                auxiliary: l.auxiliary.clone(),
                debit: l.debit,
                credit: l.credit,
                balance,
            });
        }
    }
    let account_label = match label {
        Some(l) => l,
        None => repo::get_account(&mut conn, &account)
            .await?
            .map(|a| a.label)
            .unwrap_or_default(),
    };
    Ok(LedgerView {
        account,
        account_label,
        auxiliary: aux.map(str::to_string),
        opening,
        lines,
        debit_total,
        credit_total,
        closing: balance,
    })
}

/// GET /accounting/balance — Admin.
pub async fn balance(
    state: &AppState,
    auth: &AuthUser,
    p: BalanceParams,
) -> AppResult<BalanceView> {
    auth.require_role(&[Role::Admin])?;
    let tz = &*state.business_tz;
    let mut conn = state.db.acquire().await?;
    let (from, to) = resolve_range(
        &mut conn,
        tz,
        p.from_period.as_deref(),
        p.to_period.as_deref(),
    )
    .await?;
    let by_aux = p.auxiliaries.unwrap_or(false);
    let (before, within) = range_entries(&mut conn, tz, from, to).await?;
    // Clé (compte, auxiliaire) → ligne ; BTreeMap : tri par compte puis auxiliaire.
    let mut rows: std::collections::BTreeMap<(String, Option<String>), BalanceRow> =
        std::collections::BTreeMap::new();
    let mut apply = |l: &LineView, opening: bool| {
        let aux = if by_aux { l.auxiliary.clone() } else { None };
        let r = rows
            .entry((l.account.clone(), aux.clone()))
            .or_insert_with(|| BalanceRow {
                account: l.account.clone(),
                account_label: l.account_label.clone(),
                auxiliary: aux,
                opening: Decimal::ZERO,
                debit: Decimal::ZERO,
                credit: Decimal::ZERO,
                closing: Decimal::ZERO,
            });
        if opening {
            r.opening += l.debit - l.credit;
        } else {
            r.account_label.clone_from(&l.account_label);
            r.debit += l.debit;
            r.credit += l.credit;
        }
    };
    for l in before.iter().flat_map(|e| e.lines.iter()) {
        apply(l, true);
    }
    for l in within.iter().flat_map(|e| e.lines.iter()) {
        apply(l, false);
    }
    let mut totals = BalanceTotals::default();
    let rows: Vec<BalanceRow> = rows
        .into_values()
        .map(|mut r| {
            r.closing = r.opening + r.debit - r.credit;
            totals.opening += r.opening;
            totals.debit += r.debit;
            totals.credit += r.credit;
            totals.closing += r.closing;
            r
        })
        .collect();
    Ok(BalanceView { rows, totals })
}

/// GET /accounting/checks — Admin : excédents de caisse, compte d'attente, manques hors ligne.
pub async fn checks(state: &AppState, auth: &AuthUser, p: ChecksParams) -> AppResult<ChecksView> {
    auth.require_role(&[Role::Admin])?;
    let tz = &*state.business_tz;
    let mut conn = state.db.acquire().await?;
    let first = accounting_service::resolve_period(&mut conn, tz, p.period.as_deref()).await?;
    let (start, end) = commission_repo::month_bounds(&mut conn, tz, first).await?;
    let chart = Chart::load(&mut conn).await?;
    let suspense = chart.account(AccountRole::Suspense, None).number;
    let customers = chart.account(AccountRole::Customers, None).number;
    let suppliers = chart.account(AccountRole::Suppliers, None).number;
    let suspense_entries = entries(&mut conn, tz, first)
        .await?
        .1
        .into_iter()
        .filter(|e| e.lines.iter().any(|l| l.account == suspense))
        .collect();
    Ok(ChecksView {
        period: month_label(first),
        cash_surpluses: repo::cash_surpluses(&mut conn, start, end).await?,
        suspense_entries,
        offline_shortages: repo::offline_shortages(&mut conn, start, end).await?,
        party_mismatches: party_mismatches(&mut conn, tz, &customers, &suppliers).await?,
    })
}

/// Concordance tiers à ce jour : solde de chaque auxiliaire 411 (débit − crédit) / 401
/// (crédit − débit), toutes périodes figées et brouillards jusqu'au mois courant, comparé au
/// solde métier du tiers qui porte ce code aujourd'hui. Les codes sont comparés tels quels
/// (l'auxiliaire est le code au moment de l'écriture).
async fn party_mismatches(
    conn: &mut PgConnection,
    tz: &str,
    customers: &str,
    suppliers: &str,
) -> AppResult<Vec<PartyMismatchView>> {
    let month = current_month(conn, tz).await?;
    let (before, within) = range_entries(conn, tz, month, month).await?;
    // (kind, code) → solde comptable au sens du tiers.
    let mut acc: std::collections::BTreeMap<(&'static str, String), Decimal> =
        std::collections::BTreeMap::new();
    for l in before
        .iter()
        .chain(within.iter())
        .flat_map(|e| e.lines.iter())
    {
        let Some(aux) = &l.auxiliary else { continue };
        let (kind, signed) = if l.account == customers {
            ("customer", l.debit - l.credit)
        } else if l.account == suppliers {
            ("supplier", l.credit - l.debit)
        } else {
            continue;
        };
        *acc.entry((kind, aux.clone())).or_default() += signed;
    }
    let mut out = Vec::new();
    for p in repo::party_balances(conn).await? {
        let kind = if p.kind == "customer" {
            "customer"
        } else {
            "supplier"
        };
        let accounting = acc.remove(&(kind, p.code.clone())).unwrap_or_default();
        if accounting != p.balance {
            out.push(PartyMismatchView {
                kind: kind.to_string(),
                code: p.code,
                name: Some(p.name),
                operational_balance: Some(p.balance),
                accounting_balance: accounting,
            });
        }
    }
    // Auxiliaires sans tiers actuel (code renommé ou supprimé) restés non soldés.
    for ((kind, code), accounting) in acc {
        if !accounting.is_zero() {
            out.push(PartyMismatchView {
                kind: kind.to_string(),
                code,
                name: None,
                operational_balance: None,
                accounting_balance: accounting,
            });
        }
    }
    out.sort_by(|a, b| (&a.kind, &a.code).cmp(&(&b.kind, &b.code)));
    Ok(out)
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
