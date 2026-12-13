//! Brouillard comptable : écritures d'un mois calculées à la lecture depuis les tables métier
//! (lecture seule). Chaque source pousse ses écritures dans le vecteur ; `EntryBuilder` garantit
//! lignes nulles omises et écriture vide omise.

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    dto::accounting::{JournalParams, JournalView},
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::accounting::{
        AccountRole, DraftEntry, DraftLine, FlowSource, Journal, SaleSource, TreasurySource,
    },
    models::user::Role,
    repositories::{accounting_repo as repo, commission_repo, settings_repo},
    services::{
        accounting_chart::{AccountRef, Chart},
        accounting_close_service,
    },
    state::AppState,
};

/// Auxiliaire des ventes sans client.
const COUNTER: &str = "COMPTOIR";
/// Libellé des écritures de reprise (journal `AN`).
const OPENING_LABEL: &str = "Reprise des soldes d'ouverture";

/// Construction d'une écriture : lignes à zéro omises, écriture sans ligne omise.
struct EntryBuilder {
    entry: DraftEntry,
}

impl EntryBuilder {
    #[allow(clippy::too_many_arguments)]
    fn new(
        journal: Journal,
        at: DateTime<Utc>,
        date: NaiveDate,
        depot_id: Uuid,
        depot_code: String,
        piece: &str,
        label: &str,
        source_type: &str,
        source_id: &str,
    ) -> Self {
        Self {
            entry: DraftEntry {
                journal,
                at,
                date,
                depot_id,
                depot_code,
                piece: piece.to_string(),
                label: label.to_string(),
                source_type: source_type.to_string(),
                source_id: source_id.to_string(),
                lines: Vec::new(),
            },
        }
    }

    fn push(&mut self, acc: &AccountRef, aux: Option<&str>, debit: Decimal, credit: Decimal) {
        if debit.is_zero() && credit.is_zero() {
            return;
        }
        self.entry.lines.push(DraftLine {
            account: acc.number.clone(),
            account_label: acc.label.clone(),
            auxiliary: aux.map(str::to_string),
            label: self.entry.label.clone(),
            debit,
            credit,
        });
    }

    fn debit(&mut self, acc: &AccountRef, aux: Option<&str>, amount: Decimal) {
        self.push(acc, aux, amount, Decimal::ZERO);
    }

    fn credit(&mut self, acc: &AccountRef, aux: Option<&str>, amount: Decimal) {
        self.push(acc, aux, Decimal::ZERO, amount);
    }

    fn build(self) -> Option<DraftEntry> {
        (!self.entry.lines.is_empty()).then_some(self.entry)
    }
}

/// Contre-passation exacte : débits ↔ crédits, nouvelle date et nouvelle source.
fn reversal(
    original: &DraftEntry,
    at: DateTime<Utc>,
    date: NaiveDate,
    source_type: &str,
    label: &str,
) -> DraftEntry {
    DraftEntry {
        at,
        date,
        label: label.to_string(),
        source_type: source_type.to_string(),
        lines: original
            .lines
            .iter()
            .map(|l| DraftLine {
                label: label.to_string(),
                debit: l.credit,
                credit: l.debit,
                ..l.clone()
            })
            .collect(),
        ..original.clone()
    }
}

/// Toutes les écritures du mois `[first, first + 1 mois[`, triées par
/// `(at, journal, source_type, source_id)`.
pub async fn draft(
    conn: &mut PgConnection,
    tz: &str,
    first: NaiveDate,
) -> AppResult<Vec<DraftEntry>> {
    let (start, end) = commission_repo::month_bounds(conn, tz, first).await?;
    let chart = Chart::load(conn).await?;
    let mut out = Vec::new();
    sales_entries(conn, tz, &chart, (start, end), &mut out).await?;
    returns_entries(conn, tz, &chart, (start, end), &mut out).await?;
    purchases_entries(conn, tz, &chart, (start, end), &mut out).await?;
    flows_entries(conn, tz, &chart, (start, end), &mut out).await?;
    treasury_entries(conn, tz, &chart, (start, end), &mut out).await?;
    expenses_entries(conn, tz, &chart, (start, end), &mut out).await?;
    stock_variation_entries(conn, &chart, first, (start, end), &mut out).await?;
    opening_entries(conn, tz, &chart, (start, end), &mut out).await?;
    out.sort_by(|a, b| {
        (a.at, a.journal, &a.source_type, &a.source_id).cmp(&(
            b.at,
            b.journal,
            &b.source_type,
            &b.source_id,
        ))
    });
    Ok(out)
}

fn in_range(t: DateTime<Utc>, (start, end): (DateTime<Utc>, DateTime<Utc>)) -> bool {
    t >= start && t < end
}

fn sale_piece(s: &SaleSource) -> &str {
    s.invoice_number.as_deref().unwrap_or(&s.number)
}

/// Ventes, règlements et annulations dont la date (création ou annulation) tombe dans le mois.
async fn sales_entries(
    conn: &mut PgConnection,
    tz: &str,
    chart: &Chart,
    bounds: (DateTime<Utc>, DateTime<Utc>),
    out: &mut Vec<DraftEntry>,
) -> AppResult<()> {
    let customers = chart.account(AccountRole::Customers, None);
    let goods = chart.account(AccountRole::SalesGoods, None);
    let services = chart.account(AccountRole::SalesServices, None);
    let deposits = chart.account(AccountRole::ContainerDeposits, None);
    let mobile = chart.account(AccountRole::MobileMoney, None);
    let card = chart.account(AccountRole::Card, None);
    let bank = chart.account(AccountRole::BankTransfer, None);
    for s in repo::sales_in_period(conn, tz, bounds.0, bounds.1).await? {
        let aux = s.customer_code.as_deref().unwrap_or(COUNTER);
        let depot_code = chart.depot_code(s.depot_id);
        let id = s.id.to_string();
        let mut label = format!("Vente {} {aux}", s.number);
        if s.is_offline
            && let Some(at) = &s.offline_at
        {
            label.push_str(&format!(" (hors ligne {at})"));
        }
        let cash_net = s.cash_total - s.change_due;
        let mut sale = EntryBuilder::new(
            Journal::Ve,
            s.created_at,
            s.created_date,
            s.depot_id,
            depot_code.clone(),
            sale_piece(&s),
            &label,
            "sale",
            &id,
        );
        sale.debit(&customers, Some(aux), s.total + s.deposit_total);
        sale.credit(&goods, None, s.goods_total);
        sale.credit(&services, None, s.services_total);
        sale.credit(&deposits, None, s.deposit_total);
        let sale = sale.build();

        let pay_journal = if cash_net > Decimal::ZERO {
            Journal::Ca
        } else {
            Journal::Od
        };
        let mut pay = EntryBuilder::new(
            pay_journal,
            s.created_at,
            s.created_date,
            s.depot_id,
            depot_code,
            sale_piece(&s),
            &format!("Règlement vente {} {aux}", s.number),
            "sale_payment",
            &id,
        );
        let received = cash_net + s.mobile_total + s.card_total + s.bank_total;
        pay.debit(
            &chart.account(AccountRole::CashRegister, Some(s.depot_id)),
            None,
            cash_net,
        );
        pay.debit(&mobile, None, s.mobile_total);
        pay.debit(&card, None, s.card_total);
        pay.debit(&bank, None, s.bank_total);
        pay.credit(&customers, Some(aux), received);
        let pay = pay.build();

        if in_range(s.created_at, bounds) {
            out.extend(sale.iter().cloned());
            out.extend(pay.iter().cloned());
        }
        if let Some(cancelled_at) = s.cancelled_at
            && in_range(cancelled_at, bounds)
        {
            let date = s.cancelled_date.unwrap_or(s.created_date);
            let label = format!("Annulation {}", s.number);
            out.extend(
                sale.iter()
                    .map(|e| reversal(e, cancelled_at, date, "sale_cancel", &label)),
            );
            out.extend(
                pay.iter()
                    .map(|e| reversal(e, cancelled_at, date, "sale_payment_cancel", &label)),
            );
        }
    }
    Ok(())
}

/// Retours de vente et remboursements du mois.
async fn returns_entries(
    conn: &mut PgConnection,
    tz: &str,
    chart: &Chart,
    bounds: (DateTime<Utc>, DateTime<Utc>),
    out: &mut Vec<DraftEntry>,
) -> AppResult<()> {
    let customers = chart.account(AccountRole::Customers, None);
    let goods = chart.account(AccountRole::SalesGoods, None);
    let services = chart.account(AccountRole::SalesServices, None);
    let other = chart.account(AccountRole::OtherRefunds, None);
    for r in repo::returns_in_period(conn, tz, bounds.0, bounds.1).await? {
        let aux = r.customer_code.as_deref().unwrap_or(COUNTER);
        let depot_code = chart.depot_code(r.depot_id);
        let id = r.id.to_string();
        let piece = r.credit_note_number.as_deref().unwrap_or(&r.number);
        let mut ret = EntryBuilder::new(
            Journal::Ve,
            r.created_at,
            r.created_date,
            r.depot_id,
            depot_code.clone(),
            piece,
            &format!("Retour {} {aux}", r.number),
            "sale_return",
            &id,
        );
        ret.debit(&goods, None, r.goods_refund);
        ret.debit(&services, None, r.services_refund);
        ret.credit(&customers, Some(aux), r.refund_total);
        out.extend(ret.build());

        let (journal, counter) = match r.refund_method.as_str() {
            "cash" => (
                Journal::Ca,
                chart.account(AccountRole::CashRegister, Some(r.depot_id)),
            ),
            "other" => (Journal::Od, other.clone()),
            _ => continue,
        };
        let mut refund = EntryBuilder::new(
            journal,
            r.created_at,
            r.created_date,
            r.depot_id,
            depot_code,
            piece,
            &format!("Remboursement retour {} {aux}", r.number),
            "sale_return_refund",
            &id,
        );
        refund.debit(&customers, Some(aux), r.refund_total);
        refund.credit(&counter, None, r.refund_total);
        out.extend(refund.build());
    }
    Ok(())
}

/// Journal et compte de trésorerie d'un moyen de paiement : espèces → CA / caisse du dépôt,
/// sinon OD / compte de virement de fonds du moyen.
fn method_account(chart: &Chart, method: &str, depot_id: Uuid) -> (Journal, AccountRef) {
    let role = match method {
        "cash" => {
            return (
                Journal::Ca,
                chart.account(AccountRole::CashRegister, Some(depot_id)),
            );
        }
        "mobile_money" => AccountRole::MobileMoney,
        "card" => AccountRole::Card,
        _ => AccountRole::BankTransfer,
    };
    (Journal::Od, chart.account(role, None))
}

/// Achats du mois : D achats / C fournisseur.
async fn purchases_entries(
    conn: &mut PgConnection,
    tz: &str,
    chart: &Chart,
    bounds: (DateTime<Utc>, DateTime<Utc>),
    out: &mut Vec<DraftEntry>,
) -> AppResult<()> {
    let purchases = chart.account(AccountRole::Purchases, None);
    let suppliers = chart.account(AccountRole::Suppliers, None);
    for p in repo::purchases_in_period(conn, tz, bounds.0, bounds.1).await? {
        let mut label = format!("Achat {} {}", p.number, p.supplier_code);
        if let Some(r) = p
            .supplier_reference
            .as_deref()
            .filter(|r| !r.trim().is_empty())
        {
            label.push(' ');
            label.push_str(r.trim());
        }
        let mut e = EntryBuilder::new(
            Journal::Ac,
            p.created_at,
            p.created_date,
            p.depot_id,
            chart.depot_code(p.depot_id),
            &p.number,
            &label,
            "purchase",
            &p.id.to_string(),
        );
        e.debit(&purchases, None, p.total);
        e.credit(&suppliers, Some(&p.supplier_code), p.total);
        out.extend(e.build());
    }
    Ok(())
}

/// Règlements fournisseurs et clients, remboursements de consigne, versements de commission.
async fn flows_entries(
    conn: &mut PgConnection,
    tz: &str,
    chart: &Chart,
    (start, end): (DateTime<Utc>, DateTime<Utc>),
    out: &mut Vec<DraftEntry>,
) -> AppResult<()> {
    let suppliers = chart.account(AccountRole::Suppliers, None);
    let customers = chart.account(AccountRole::Customers, None);
    let deposits = chart.account(AccountRole::ContainerDeposits, None);
    let commissions = chart.account(AccountRole::Commissions, None);
    let entry = |f: &FlowSource, journal: Journal, label: &str, source_type: &str| {
        EntryBuilder::new(
            journal,
            f.created_at,
            f.created_date,
            f.depot_id,
            chart.depot_code(f.depot_id),
            &f.piece,
            label,
            source_type,
            &f.id,
        )
    };
    let with_ref = |base: String, f: &FlowSource| match f.reference.as_deref() {
        Some(r) => format!("{base} ({r})"),
        None => base,
    };

    for f in repo::supplier_payments_in_period(conn, tz, start, end).await? {
        let (journal, treasury) = method_account(chart, &f.method, f.depot_id);
        let aux = f.party_code.as_deref();
        let label = format!("Règlement fournisseur {}", aux.unwrap_or_default());
        let mut e = entry(&f, journal, &label, "supplier_payment");
        e.debit(&suppliers, aux, f.amount);
        e.credit(&treasury, None, f.amount);
        out.extend(e.build());
    }
    for f in repo::customer_payments_in_period(conn, tz, start, end).await? {
        let (journal, treasury) = method_account(chart, &f.method, f.depot_id);
        let aux = f.party_code.as_deref();
        let label = with_ref(format!("Règlement client {}", aux.unwrap_or_default()), &f);
        let mut e = entry(&f, journal, &label, "customer_payment");
        e.debit(&treasury, None, f.amount);
        e.credit(&customers, aux, f.amount);
        out.extend(e.build());
    }
    for f in repo::deposit_refunds_in_period(conn, tz, start, end).await? {
        let (journal, cash) = method_account(chart, &f.method, f.depot_id);
        let mut e = entry(&f, journal, "Remboursement de consigne", "deposit_refund");
        e.debit(&deposits, None, f.amount);
        e.credit(&cash, None, f.amount);
        out.extend(e.build());
    }
    for f in repo::commission_payouts_in_period(conn, tz, start, end).await? {
        let (journal, cash) = method_account(chart, &f.method, f.depot_id);
        let label = with_ref(
            format!("Commission {}", f.party_code.as_deref().unwrap_or_default()),
            &f,
        );
        let mut e = entry(&f, journal, &label, "commission_payout");
        e.debit(&commissions, None, f.amount);
        e.credit(&cash, None, f.amount);
        out.extend(e.build());
    }
    Ok(())
}

/// Pièce d'un mouvement de trésorerie : session de caisse liée, sinon `TR-{id}`.
fn treasury_piece(m: &TreasurySource) -> String {
    match (m.reference_type.as_deref(), m.reference_id.as_deref()) {
        (Some("cash_session"), Some(r)) => format!("CS-{}", short(r)),
        _ => format!("TR-{}", m.id),
    }
}

fn short(id: &str) -> &str {
    id.get(..8).unwrap_or(id)
}

/// Caisse ↔ coffre, entrées/sorties bancaires, ajustements, versements coffre ↔ banque.
async fn treasury_entries(
    conn: &mut PgConnection,
    tz: &str,
    chart: &Chart,
    (start, end): (DateTime<Utc>, DateTime<Utc>),
    out: &mut Vec<DraftEntry>,
) -> AppResult<()> {
    let suspense = chart.account(AccountRole::Suspense, None);
    let movements = repo::treasury_in_period(conn, tz, start, end).await?;
    let main = chart.main_depot();
    for m in &movements {
        let treasury = chart.account(AccountRole::Treasury, Some(m.account_id));
        let id = m.id.to_string();
        let piece = treasury_piece(m);
        match m.movement_type.as_str() {
            // Caisse ↔ coffre (coffre seulement) : le montant est vu du coffre.
            "session_open" | "session_close" | "cash_in" | "cash_out" => {
                let Some(depot_id) = m.depot_id else { continue };
                let register = chart.account(AccountRole::CashRegister, Some(depot_id));
                let label = match m.movement_type.as_str() {
                    "session_open" => "Fond de caisse",
                    "session_close" => "Reversement de caisse au coffre",
                    "cash_in" => "Apport en caisse",
                    _ => "Retrait de caisse",
                };
                let mut e = EntryBuilder::new(
                    Journal::Ca,
                    m.created_at,
                    m.created_date,
                    depot_id,
                    chart.depot_code(depot_id),
                    &piece,
                    label,
                    "treasury",
                    &id,
                );
                let amount = m.amount.abs();
                if m.amount < Decimal::ZERO {
                    e.debit(&register, None, amount);
                    e.credit(&treasury, None, amount);
                } else {
                    e.debit(&treasury, None, amount);
                    e.credit(&register, None, amount);
                }
                out.extend(e.build());
            }
            "bank_in" | "bank_out" | "adjustment" => {
                let Some(depot_id) = m.depot_id.or(main) else {
                    continue;
                };
                let journal = if m.kind == "bank" {
                    Journal::Bq
                } else {
                    Journal::Ca
                };
                let label = m
                    .reason
                    .as_deref()
                    .filter(|r| !r.trim().is_empty())
                    .unwrap_or("Mouvement de trésorerie");
                let mut e = EntryBuilder::new(
                    journal,
                    m.created_at,
                    m.created_date,
                    depot_id,
                    chart.depot_code(depot_id),
                    &piece,
                    label,
                    "treasury",
                    &id,
                );
                let amount = m.amount.abs();
                if m.amount > Decimal::ZERO {
                    e.debit(&treasury, None, amount);
                    e.credit(&suspense, None, amount);
                } else {
                    e.debit(&suspense, None, amount);
                    e.credit(&treasury, None, amount);
                }
                out.extend(e.build());
            }
            // Reprise d'un solde de trésorerie : D trésorerie / C reprise des soldes (AN).
            "opening" => {
                let Some(depot_id) = m.depot_id.or(main) else {
                    continue;
                };
                let mut e = EntryBuilder::new(
                    Journal::An,
                    m.created_at,
                    m.created_date,
                    depot_id,
                    chart.depot_code(depot_id),
                    &piece,
                    OPENING_LABEL,
                    "treasury",
                    &id,
                );
                let opening = chart.account(AccountRole::OpeningBalance, None);
                e.debit(&treasury, None, m.amount);
                e.credit(&opening, None, m.amount);
                out.extend(e.build());
            }
            // Versement : une écriture à la date de la jambe d'entrée.
            "transfer_in" => {
                let Some(tid) = m.transfer_id else { continue };
                let Some(from) = movements
                    .iter()
                    .find(|o| o.transfer_id == Some(tid) && o.movement_type == "transfer_out")
                else {
                    continue;
                };
                let Some(depot_id) = m.depot_id.or(from.depot_id).or(main) else {
                    continue;
                };
                let tid = tid.to_string();
                let mut e = EntryBuilder::new(
                    Journal::Bq,
                    m.created_at,
                    m.created_date,
                    depot_id,
                    chart.depot_code(depot_id),
                    &format!("VIR-{}", short(&tid)),
                    "Versement de fonds",
                    "treasury_transfer",
                    &tid,
                );
                e.debit(&treasury, None, m.amount);
                e.credit(
                    &chart.account(AccountRole::Treasury, Some(from.account_id)),
                    None,
                    m.amount,
                );
                out.extend(e.build());
            }
            _ => {}
        }
    }
    let shortage = chart.account(AccountRole::CashShortage, None);
    for s in repo::shortages_in_period(conn, tz, start, end).await? {
        let id = s.id.to_string();
        let mut e = EntryBuilder::new(
            Journal::Ca,
            s.closed_at,
            s.closed_date,
            s.depot_id,
            chart.depot_code(s.depot_id),
            &format!("CS-{}", short(&id)),
            "Manquant de caisse",
            "cash_shortage",
            &id,
        );
        e.debit(&shortage, None, -s.difference);
        e.credit(
            &chart.account(AccountRole::CashRegister, Some(s.depot_id)),
            None,
            -s.difference,
        );
        out.extend(e.build());
    }
    Ok(())
}

/// Dépenses (D catégorie / C trésorerie payeuse) et leurs annulations (contre-passation).
async fn expenses_entries(
    conn: &mut PgConnection,
    tz: &str,
    chart: &Chart,
    bounds: (DateTime<Utc>, DateTime<Utc>),
    out: &mut Vec<DraftEntry>,
) -> AppResult<()> {
    for x in repo::expenses_in_period(conn, tz, bounds.0, bounds.1).await? {
        let journal = if x.account_kind == "bank" {
            Journal::Bq
        } else {
            Journal::Ca
        };
        let label = format!("{} — {} — {}", x.category_name, x.payee, x.reason);
        let mut e = EntryBuilder::new(
            journal,
            x.created_at,
            x.created_date,
            x.depot_id,
            chart.depot_code(x.depot_id),
            &x.number,
            &label,
            "expense",
            &x.id.to_string(),
        );
        e.debit(
            &chart.account(AccountRole::ExpenseCategory, Some(x.category_id)),
            None,
            x.amount,
        );
        e.credit(
            &chart.account(AccountRole::Treasury, Some(x.account_id)),
            None,
            x.amount,
        );
        let entry = e.build();
        if in_range(x.created_at, bounds) {
            out.extend(entry.iter().cloned());
        }
        if let Some(at) = x.cancelled_at
            && in_range(at, bounds)
        {
            let date = x.cancelled_date.unwrap_or(x.created_date);
            let label = format!("Annulation {}", x.number);
            out.extend(
                entry
                    .iter()
                    .map(|e| reversal(e, at, date, "expense_cancel", &label)),
            );
        }
    }
    Ok(())
}

/// Variation de stock mensuelle par dépôt, datée du dernier jour du mois (dernière écriture).
async fn stock_variation_entries(
    conn: &mut PgConnection,
    chart: &Chart,
    first: NaiveDate,
    (start, end): (DateTime<Utc>, DateTime<Utc>),
    out: &mut Vec<DraftEntry>,
) -> AppResult<()> {
    let stock = chart.account(AccountRole::Stock, None);
    let variation = chart.account(AccountRole::StockVariation, None);
    let at = end - chrono::Duration::microseconds(1);
    let date = first
        .checked_add_months(chrono::Months::new(1))
        .and_then(|d| d.pred_opt())
        .unwrap_or(first);
    let month = first.format("%Y-%m").to_string();
    for (depot_id, delta) in repo::stock_variation_in_period(conn, start, end).await? {
        let code = chart.depot_code(depot_id);
        let mut e = EntryBuilder::new(
            Journal::Od,
            at,
            date,
            depot_id,
            code.clone(),
            &format!("STK-{month}-{code}"),
            &format!("Variation de stock {month} {code}"),
            "stock_variation",
            &format!("{month}-{depot_id}"),
        );
        if delta > Decimal::ZERO {
            e.debit(&stock, None, delta);
            e.credit(&variation, None, delta);
        } else {
            e.debit(&variation, None, -delta);
            e.credit(&stock, None, -delta);
        }
        out.extend(e.build());
    }
    Ok(())
}

/// À-nouveaux de reprise (journal `AN`) : une écriture par reprise de soldes (clients,
/// fournisseurs, stock), contrepartie unique sur le rôle `OpeningBalance`.
async fn opening_entries(
    conn: &mut PgConnection,
    tz: &str,
    chart: &Chart,
    (start, end): (DateTime<Utc>, DateTime<Utc>),
    out: &mut Vec<DraftEntry>,
) -> AppResult<()> {
    let opening = chart.account(AccountRole::OpeningBalance, None);
    let customers = chart.account(AccountRole::Customers, None);
    let suppliers = chart.account(AccountRole::Suppliers, None);
    let stock = chart.account(AccountRole::Stock, None);
    for i in repo::imports_in_period(conn, tz, start, end).await? {
        let id = i.id.to_string();
        let mut e = EntryBuilder::new(
            Journal::An,
            i.created_at,
            i.created_date,
            i.depot_id,
            chart.depot_code(i.depot_id),
            &format!("REP-{}", short(&id)),
            OPENING_LABEL,
            "import",
            &id,
        );
        // Montant net porté par les tiers / le stock au débit (+) ou au crédit (−).
        let mut net = Decimal::ZERO;
        match i.kind.as_str() {
            "customers" => {
                for (code, amount) in repo::opening_customer_entries(conn, &id).await? {
                    if amount > Decimal::ZERO {
                        e.debit(&customers, Some(&code), amount);
                    } else {
                        e.credit(&customers, Some(&code), -amount);
                    }
                    net += amount;
                }
            }
            "suppliers" => {
                for (code, amount) in repo::opening_supplier_entries(conn, &id).await? {
                    if amount > Decimal::ZERO {
                        e.credit(&suppliers, Some(&code), amount);
                    } else {
                        e.debit(&suppliers, Some(&code), -amount);
                    }
                    net -= amount;
                }
            }
            "stock" => {
                let value = repo::opening_stock_value(conn, &id).await?;
                e.debit(&stock, None, value);
                net += value;
            }
            _ => continue,
        }
        if net > Decimal::ZERO {
            e.credit(&opening, None, net);
        } else {
            e.debit(&opening, None, -net);
        }
        out.extend(e.build());
    }
    Ok(())
}

/// Premier jour du mois demandé, ou du mois courant ; mois futur refusé.
pub async fn resolve_period(
    conn: &mut PgConnection,
    tz: &str,
    period: Option<&str>,
) -> AppResult<NaiveDate> {
    use chrono::Datelike;
    let today = commission_repo::local_today(conn, tz).await?;
    let current = today.with_day(1).unwrap_or(today);
    let first = match period {
        Some(p) => crate::services::commission_service::parse_month(p)?,
        None => current,
    };
    if first > current {
        return Err(AppError::BadRequest("period : mois futur".into()));
    }
    Ok(first)
}

/// Journal d'un mois (brouillard, provisoire), filtrable par journal et dépôt. Admin.
pub async fn journal(
    state: &AppState,
    auth: &AuthUser,
    params: JournalParams,
) -> AppResult<JournalView> {
    auth.require_role(&[Role::Admin])?;
    let tz = &*state.business_tz;
    let mut conn = state.db.acquire().await?;
    let first = resolve_period(&mut conn, tz, params.period.as_deref()).await?;
    let currency = settings_repo::currency(&mut conn).await?;
    let (provisional, entries) =
        accounting_close_service::entries_with_depot(&mut conn, tz, first).await?;
    let entries = entries
        .into_iter()
        .filter(|(_, e)| params.journal.is_none_or(|j| e.journal == j))
        .filter(|(d, _)| params.depot_id.is_none_or(|x| *d == x))
        .map(|(_, e)| e)
        .collect();
    Ok(JournalView {
        period: first.format("%Y-%m").to_string(),
        provisional,
        currency_label: currency.label,
        entries,
    })
}
