//! Plan de comptes, affectations et rangs (dépôts, comptes bancaires) de la comptabilité.

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::dto::accounting::{AccountView, CashSurplusView, OfflineShortageView, PartyBalance};
use crate::models::accounting::{
    ClosedPeriod, ExpenseSource, FlowSource, FrozenEntry, FrozenLine, PurchaseSource, ReturnSource,
    SaleSource, ShortageSource, TreasurySource,
};

pub async fn list_accounts(conn: &mut PgConnection) -> Result<Vec<AccountView>, sqlx::Error> {
    sqlx::query_as(
        "SELECT a.number, a.label, a.is_active, \
         (EXISTS (SELECT 1 FROM accounting_mappings m WHERE m.account_number = a.number) \
          OR EXISTS (SELECT 1 FROM journal_lines l WHERE l.account_number = a.number)) AS used \
         FROM accounting_accounts a ORDER BY a.number",
    )
    .fetch_all(conn)
    .await
}

pub async fn get_account(
    conn: &mut PgConnection,
    number: &str,
) -> Result<Option<AccountView>, sqlx::Error> {
    sqlx::query_as(
        "SELECT a.number, a.label, a.is_active, \
         (EXISTS (SELECT 1 FROM accounting_mappings m WHERE m.account_number = a.number) \
          OR EXISTS (SELECT 1 FROM journal_lines l WHERE l.account_number = a.number)) AS used \
         FROM accounting_accounts a WHERE a.number = $1",
    )
    .bind(number)
    .fetch_optional(conn)
    .await
}

/// Verrou exclusif du compte (modification, suppression).
pub async fn lock_account(
    conn: &mut PgConnection,
    number: &str,
) -> Result<Option<(String, bool)>, sqlx::Error> {
    sqlx::query_as("SELECT label, is_active FROM accounting_accounts WHERE number = $1 FOR UPDATE")
        .bind(number)
        .fetch_optional(conn)
        .await
}

/// Verrou partagé du compte (affectation : empêche sa désactivation / suppression concurrente).
pub async fn share_lock_account(
    conn: &mut PgConnection,
    number: &str,
) -> Result<Option<bool>, sqlx::Error> {
    sqlx::query_scalar("SELECT is_active FROM accounting_accounts WHERE number = $1 FOR SHARE")
        .bind(number)
        .fetch_optional(conn)
        .await
}

/// `false` si le numéro existe déjà.
pub async fn insert_account(
    conn: &mut PgConnection,
    number: &str,
    label: &str,
) -> Result<bool, sqlx::Error> {
    let r = sqlx::query(
        "INSERT INTO accounting_accounts (number, label) VALUES ($1, $2) \
         ON CONFLICT (number) DO NOTHING",
    )
    .bind(number)
    .bind(label)
    .execute(conn)
    .await?;
    Ok(r.rows_affected() == 1)
}

pub async fn update_account(
    conn: &mut PgConnection,
    number: &str,
    label: &str,
    is_active: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE accounting_accounts SET label = $2, is_active = $3 WHERE number = $1")
        .bind(number)
        .bind(label)
        .bind(is_active)
        .execute(conn)
        .await?;
    Ok(())
}

pub async fn delete_account(conn: &mut PgConnection, number: &str) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM accounting_accounts WHERE number = $1")
        .bind(number)
        .execute(conn)
        .await?;
    Ok(())
}

/// Une affectation explicite vise-t-elle ce compte ?
pub async fn is_mapped(conn: &mut PgConnection, number: &str) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM accounting_mappings WHERE account_number = $1)",
    )
    .bind(number)
    .fetch_one(conn)
    .await
}

/// Le compte figure-t-il dans une écriture figée (copie sans clé étrangère) ?
pub async fn in_journal(conn: &mut PgConnection, number: &str) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM journal_lines WHERE account_number = $1)")
        .bind(number)
        .fetch_one(conn)
        .await
}

/// Affectations explicites : (rôle, clé, numéro de compte).
pub async fn explicit_mappings(
    conn: &mut PgConnection,
) -> Result<Vec<(String, Option<Uuid>, String)>, sqlx::Error> {
    sqlx::query_as("SELECT role, key_id, account_number FROM accounting_mappings")
        .fetch_all(conn)
        .await
}

pub async fn upsert_mapping(
    conn: &mut PgConnection,
    role: &str,
    key: Option<Uuid>,
    number: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO accounting_mappings (role, key_id, account_number) VALUES ($1, $2, $3) \
         ON CONFLICT (role, key_id) DO UPDATE SET account_number = EXCLUDED.account_number",
    )
    .bind(role)
    .bind(key)
    .bind(number)
    .execute(conn)
    .await?;
    Ok(())
}

/// Ancien numéro de l'affectation explicite supprimée, s'il y en avait une.
pub async fn delete_mapping(
    conn: &mut PgConnection,
    role: &str,
    key: Option<Uuid>,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar(
        "DELETE FROM accounting_mappings WHERE role = $1 AND key_id IS NOT DISTINCT FROM $2 \
         RETURNING account_number",
    )
    .bind(role)
    .bind(key)
    .fetch_optional(conn)
    .await
}

pub async fn mapping_of(
    conn: &mut PgConnection,
    role: &str,
    key: Option<Uuid>,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT account_number FROM accounting_mappings \
         WHERE role = $1 AND key_id IS NOT DISTINCT FROM $2",
    )
    .bind(role)
    .bind(key)
    .fetch_optional(conn)
    .await
}

/// Dépôts (tous, actifs ou non) : (id, code, rang par ancienneté).
pub async fn depots_ranked(
    conn: &mut PgConnection,
) -> Result<Vec<(Uuid, String, i64)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, code, ROW_NUMBER() OVER (ORDER BY created_at, id) FROM depots \
         ORDER BY created_at, id",
    )
    .fetch_all(conn)
    .await
}

/// Comptes de trésorerie : (id, nature, intitulé de clé, rang). Le rang d'un coffre est celui de
/// son dépôt, celui d'une banque son rang parmi les comptes `bank` (actifs ou non).
pub async fn treasury_ranked(
    conn: &mut PgConnection,
) -> Result<Vec<(Uuid, String, String, i64)>, sqlx::Error> {
    sqlx::query_as(
        "WITH d AS (SELECT id, ROW_NUMBER() OVER (ORDER BY created_at, id) AS rank FROM depots), \
         b AS (SELECT id, ROW_NUMBER() OVER (ORDER BY created_at, id) AS rank \
               FROM treasury_accounts WHERE kind = 'bank') \
         SELECT t.id, t.kind, \
                CASE WHEN t.kind = 'bank' THEN COALESCE(NULLIF(btrim(t.bank_name), ''), t.name) \
                     ELSE t.name END, \
                COALESCE(d.rank, b.rank, 0) \
         FROM treasury_accounts t \
         LEFT JOIN d ON d.id = t.depot_id LEFT JOIN b ON b.id = t.id \
         ORDER BY t.created_at, t.id",
    )
    .fetch_all(conn)
    .await
}

pub async fn expense_categories(
    conn: &mut PgConnection,
) -> Result<Vec<(Uuid, String)>, sqlx::Error> {
    sqlx::query_as("SELECT id, name FROM expense_categories ORDER BY created_at, id")
        .fetch_all(conn)
        .await
}

pub async fn depot_exists(conn: &mut PgConnection, id: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM depots WHERE id = $1)")
        .bind(id)
        .fetch_one(conn)
        .await
}

pub async fn treasury_exists(conn: &mut PgConnection, id: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM treasury_accounts WHERE id = $1)")
        .bind(id)
        .fetch_one(conn)
        .await
}

pub async fn category_exists(conn: &mut PgConnection, id: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM expense_categories WHERE id = $1)")
        .bind(id)
        .fetch_one(conn)
        .await
}

/// Ventes créées ou annulées dans `[start, end[`, avec totaux par nature et par moyen de paiement.
pub async fn sales_in_period(
    conn: &mut PgConnection,
    tz: &str,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
) -> Result<Vec<SaleSource>, sqlx::Error> {
    sqlx::query_as(
        "SELECT s.id, s.depot_id, s.number, i.number AS invoice_number, cu.code AS customer_code, \
                s.created_at, (s.created_at AT TIME ZONE $1)::date AS created_date, \
                s.cancelled_at, (s.cancelled_at AT TIME ZONE $1)::date AS cancelled_date, \
                s.is_offline, \
                to_char(s.client_created_at AT TIME ZONE $1, 'YYYY-MM-DD HH24:MI') AS offline_at, \
                s.total, s.deposit_total, s.change_due, \
                COALESCE((SELECT SUM(l.line_total) FROM sale_lines l JOIN products p ON p.id = l.product_id \
                          WHERE l.sale_id = s.id AND p.kind = 'product'), 0) AS goods_total, \
                COALESCE((SELECT SUM(l.line_total) FROM sale_lines l JOIN products p ON p.id = l.product_id \
                          WHERE l.sale_id = s.id AND p.kind = 'service'), 0) AS services_total, \
                COALESCE((SELECT SUM(amount) FROM sale_payments WHERE sale_id = s.id AND method = 'cash'), 0) AS cash_total, \
                COALESCE((SELECT SUM(amount) FROM sale_payments WHERE sale_id = s.id AND method = 'mobile_money'), 0) AS mobile_total, \
                COALESCE((SELECT SUM(amount) FROM sale_payments WHERE sale_id = s.id AND method = 'card'), 0) AS card_total, \
                COALESCE((SELECT SUM(amount) FROM sale_payments WHERE sale_id = s.id AND method = 'bank_transfer'), 0) AS bank_total \
         FROM sales s \
         LEFT JOIN customers cu ON cu.id = s.customer_id \
         LEFT JOIN invoices i ON i.sale_id = s.id \
         WHERE (s.created_at >= $2 AND s.created_at < $3) \
            OR (s.cancelled_at >= $2 AND s.cancelled_at < $3) \
         ORDER BY s.created_at, s.id",
    )
    .bind(tz)
    .bind(start)
    .bind(end)
    .fetch_all(conn)
    .await
}

/// Retours de vente créés dans `[start, end[`, remboursements par nature de produit.
pub async fn returns_in_period(
    conn: &mut PgConnection,
    tz: &str,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
) -> Result<Vec<ReturnSource>, sqlx::Error> {
    sqlx::query_as(
        "SELECT r.id, r.depot_id, r.number, cn.number AS credit_note_number, cu.code AS customer_code, \
                r.created_at, (r.created_at AT TIME ZONE $1)::date AS created_date, \
                r.refund_method, r.refund_total, \
                COALESCE((SELECT SUM(l.refund_amount) FROM sale_return_lines l JOIN products p ON p.id = l.product_id \
                          WHERE l.return_id = r.id AND p.kind = 'product'), 0) AS goods_refund, \
                COALESCE((SELECT SUM(l.refund_amount) FROM sale_return_lines l JOIN products p ON p.id = l.product_id \
                          WHERE l.return_id = r.id AND p.kind = 'service'), 0) AS services_refund \
         FROM sale_returns r \
         JOIN sales s ON s.id = r.sale_id \
         LEFT JOIN customers cu ON cu.id = s.customer_id \
         LEFT JOIN credit_notes cn ON cn.sale_return_id = r.id \
         WHERE r.created_at >= $2 AND r.created_at < $3 \
         ORDER BY r.created_at, r.id",
    )
    .bind(tz)
    .bind(start)
    .bind(end)
    .fetch_all(conn)
    .await
}

/// Achats créés dans `[start, end[`.
pub async fn purchases_in_period(
    conn: &mut PgConnection,
    tz: &str,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
) -> Result<Vec<PurchaseSource>, sqlx::Error> {
    sqlx::query_as(
        "SELECT p.id, p.depot_id, p.number, su.code AS supplier_code, p.supplier_reference, \
                p.created_at, (p.created_at AT TIME ZONE $1)::date AS created_date, p.total \
         FROM purchases p JOIN suppliers su ON su.id = p.supplier_id \
         WHERE p.created_at >= $2 AND p.created_at < $3 \
         ORDER BY p.created_at, p.id",
    )
    .bind(tz)
    .bind(start)
    .bind(end)
    .fetch_all(conn)
    .await
}

/// Règlements fournisseurs (`supplier_ledger` `payment`) ; pièce = n° d'achat lié sinon `RGF-{id}`.
pub async fn supplier_payments_in_period(
    conn: &mut PgConnection,
    tz: &str,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
) -> Result<Vec<FlowSource>, sqlx::Error> {
    sqlx::query_as(
        "SELECT l.id::text AS id, l.depot_id, l.created_at, \
                (l.created_at AT TIME ZONE $1)::date AS created_date, su.code AS party_code, \
                l.payment_method AS method, -l.amount AS amount, \
                COALESCE(p.number, 'RGF-' || l.id::text) AS piece, p.number AS reference \
         FROM supplier_ledger l \
         JOIN suppliers su ON su.id = l.supplier_id \
         LEFT JOIN purchases p ON l.reference_type = 'purchase' AND p.id::text = l.reference_id \
         WHERE l.entry_type = 'payment' AND l.created_at >= $2 AND l.created_at < $3 \
         ORDER BY l.created_at, l.id",
    )
    .bind(tz)
    .bind(start)
    .bind(end)
    .fetch_all(conn)
    .await
}

/// Règlements clients (`customer_ledger` `payment`) ; pièce `RGC-{id}`.
pub async fn customer_payments_in_period(
    conn: &mut PgConnection,
    tz: &str,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
) -> Result<Vec<FlowSource>, sqlx::Error> {
    sqlx::query_as(
        "SELECT l.id::text AS id, l.depot_id, l.created_at, \
                (l.created_at AT TIME ZONE $1)::date AS created_date, cu.code AS party_code, \
                l.payment_method AS method, -l.amount AS amount, \
                'RGC-' || l.id::text AS piece, l.reference_id AS reference \
         FROM customer_ledger l JOIN customers cu ON cu.id = l.customer_id \
         WHERE l.entry_type = 'payment' AND l.created_at >= $2 AND l.created_at < $3 \
         ORDER BY l.created_at, l.id",
    )
    .bind(tz)
    .bind(start)
    .bind(end)
    .fetch_all(conn)
    .await
}

/// Remboursements de consigne anonymes (`cash_movements` `deposit_refund`) ; pièce `CONS-{id}`.
pub async fn deposit_refunds_in_period(
    conn: &mut PgConnection,
    tz: &str,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
) -> Result<Vec<FlowSource>, sqlx::Error> {
    sqlx::query_as(
        "SELECT m.id::text AS id, m.depot_id, m.created_at, \
                (m.created_at AT TIME ZONE $1)::date AS created_date, NULL::text AS party_code, \
                'cash' AS method, -m.amount AS amount, 'CONS-' || m.id::text AS piece, \
                NULL::text AS reference \
         FROM cash_movements m \
         WHERE m.movement_type = 'deposit_refund' AND m.created_at >= $2 AND m.created_at < $3 \
         ORDER BY m.created_at, m.id",
    )
    .bind(tz)
    .bind(start)
    .bind(end)
    .fetch_all(conn)
    .await
}

/// Versements de commission ; pièce `COM-{AAAA-MM}-{identifiant du vendeur}`.
pub async fn commission_payouts_in_period(
    conn: &mut PgConnection,
    tz: &str,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
) -> Result<Vec<FlowSource>, sqlx::Error> {
    sqlx::query_as(
        "SELECT c.id::text AS id, c.depot_id, c.created_at, \
                (c.created_at AT TIME ZONE $1)::date AS created_date, u.username AS party_code, \
                'cash' AS method, c.amount, \
                'COM-' || to_char(c.period, 'YYYY-MM') || '-' || u.username AS piece, \
                to_char(c.period, 'YYYY-MM') AS reference \
         FROM commission_payouts c JOIN users u ON u.id = c.seller_id \
         WHERE c.created_at >= $2 AND c.created_at < $3 \
         ORDER BY c.created_at, c.id",
    )
    .bind(tz)
    .bind(start)
    .bind(end)
    .fetch_all(conn)
    .await
}

/// Mouvements de trésorerie du mois, hors dépenses (`expense`, `expense_reversal`).
pub async fn treasury_in_period(
    conn: &mut PgConnection,
    tz: &str,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
) -> Result<Vec<TreasurySource>, sqlx::Error> {
    sqlx::query_as(
        "SELECT m.id, m.account_id, a.kind, a.depot_id, m.movement_type, m.amount, \
                m.reference_type, m.reference_id, m.transfer_id, m.reason, m.created_at, \
                (m.created_at AT TIME ZONE $1)::date AS created_date \
         FROM treasury_movements m JOIN treasury_accounts a ON a.id = m.account_id \
         WHERE m.movement_type NOT IN ('expense', 'expense_reversal') \
           AND m.created_at >= $2 AND m.created_at < $3 \
         ORDER BY m.created_at, m.id",
    )
    .bind(tz)
    .bind(start)
    .bind(end)
    .fetch_all(conn)
    .await
}

/// Sessions de caisse closes dans le mois avec un manquant.
pub async fn shortages_in_period(
    conn: &mut PgConnection,
    tz: &str,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
) -> Result<Vec<ShortageSource>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, depot_id, closed_at, (closed_at AT TIME ZONE $1)::date AS closed_date, difference \
         FROM cash_sessions \
         WHERE status = 'closed' AND difference < 0 AND closed_at >= $2 AND closed_at < $3 \
         ORDER BY closed_at, id",
    )
    .bind(tz)
    .bind(start)
    .bind(end)
    .fetch_all(conn)
    .await
}

/// Dépenses créées ou annulées dans le mois.
pub async fn expenses_in_period(
    conn: &mut PgConnection,
    tz: &str,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
) -> Result<Vec<ExpenseSource>, sqlx::Error> {
    sqlx::query_as(
        "SELECT e.id, e.depot_id, e.number, e.account_id, a.kind AS account_kind, e.category_id, \
                c.name AS category_name, e.payee, e.reason, e.amount, e.created_at, \
                (e.created_at AT TIME ZONE $1)::date AS created_date, e.cancelled_at, \
                (e.cancelled_at AT TIME ZONE $1)::date AS cancelled_date \
         FROM expenses e \
         JOIN treasury_accounts a ON a.id = e.account_id \
         JOIN expense_categories c ON c.id = e.category_id \
         WHERE (e.created_at >= $2 AND e.created_at < $3) \
            OR (e.cancelled_at >= $2 AND e.cancelled_at < $3) \
         ORDER BY e.created_at, e.id",
    )
    .bind(tz)
    .bind(start)
    .bind(end)
    .fetch_all(conn)
    .await
}

/// Σ `value_delta` de tous les mouvements de stock créés avant `end` (tous dépôts, tous types).
pub async fn stock_movements_value_before(
    conn: &mut PgConnection,
    end: DateTime<Utc>,
) -> Result<Decimal, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT COALESCE(SUM(value_delta), 0) FROM stock_movements WHERE created_at < $1",
    )
    .bind(end)
    .fetch_one(conn)
    .await
}

/// Σ `value_delta` de tous les mouvements de stock, à ce jour.
pub async fn stock_movements_value_total(conn: &mut PgConnection) -> Result<Decimal, sqlx::Error> {
    sqlx::query_scalar("SELECT COALESCE(SUM(value_delta), 0) FROM stock_movements")
        .fetch_one(conn)
        .await
}

/// Σ `stock_value` des soldes de stock actuels (tous dépôts).
pub async fn stock_items_value_total(conn: &mut PgConnection) -> Result<Decimal, sqlx::Error> {
    sqlx::query_scalar("SELECT COALESCE(SUM(stock_value), 0) FROM stock_items")
        .fetch_one(conn)
        .await
}

/// Σ `value_delta` des mouvements de stock du mois, par dépôt (sommes non nulles).
pub async fn stock_variation_in_period(
    conn: &mut PgConnection,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
) -> Result<Vec<(uuid::Uuid, Decimal)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT depot_id, SUM(value_delta) FROM stock_movements \
         WHERE created_at >= $1 AND created_at < $2 AND movement_type <> 'opening' \
         GROUP BY depot_id HAVING SUM(value_delta) <> 0 \
         ORDER BY depot_id",
    )
    .bind(start)
    .bind(end)
    .fetch_all(conn)
    .await
}

// ─── Périodes et écritures figées ──────────────────────────────────────────────────────────

/// Premier mois (fuseau métier) où une opération comptabilisable a été enregistrée.
pub async fn first_activity_month(
    conn: &mut PgConnection,
    tz: &str,
) -> Result<Option<NaiveDate>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT date_trunc('month', LEAST( \
                (SELECT MIN(created_at) FROM sales), \
                (SELECT MIN(created_at) FROM purchases), \
                (SELECT MIN(created_at) FROM treasury_movements), \
                (SELECT MIN(created_at) FROM cash_movements), \
                (SELECT MIN(created_at) FROM stock_movements), \
                (SELECT MIN(created_at) FROM customer_ledger), \
                (SELECT MIN(created_at) FROM supplier_ledger), \
                (SELECT MIN(created_at) FROM expenses), \
                (SELECT MIN(created_at) FROM commission_payouts) \
         ) AT TIME ZONE $1)::date",
    )
    .bind(tz)
    .fetch_one(conn)
    .await
}

pub async fn closed_periods(conn: &mut PgConnection) -> Result<Vec<ClosedPeriod>, sqlx::Error> {
    sqlx::query_as(
        "SELECT p.period, p.closed_at, u.full_name AS closed_by_name, p.entry_count \
         FROM accounting_periods p LEFT JOIN users u ON u.id = p.closed_by \
         ORDER BY p.period DESC",
    )
    .fetch_all(conn)
    .await
}

pub async fn is_closed(conn: &mut PgConnection, first: NaiveDate) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM accounting_periods WHERE period = $1)")
        .bind(first)
        .fetch_one(conn)
        .await
}

/// Dernier numéro d'ordre attribué dans un journal pour une année (0 si aucun).
pub async fn max_seq(
    conn: &mut PgConnection,
    journal: &str,
    year: i32,
) -> Result<i32, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT COALESCE(MAX(seq), 0) FROM journal_entries WHERE journal = $1 AND year = $2",
    )
    .bind(journal)
    .bind(year)
    .fetch_one(conn)
    .await
}

pub async fn insert_period(
    conn: &mut PgConnection,
    first: NaiveDate,
    closed_by: Uuid,
    entry_count: i32,
    debit_total: Decimal,
) -> Result<DateTime<Utc>, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO accounting_periods (period, closed_at, closed_by, entry_count, debit_total) \
         VALUES ($1, now(), $2, $3, $4) RETURNING closed_at",
    )
    .bind(first)
    .bind(closed_by)
    .bind(entry_count)
    .bind(debit_total)
    .fetch_one(conn)
    .await
}

pub struct NewJournalEntry<'a> {
    pub id: Uuid,
    pub period: NaiveDate,
    pub journal: &'a str,
    pub year: i32,
    pub seq: i32,
    pub number: &'a str,
    pub entry_date: NaiveDate,
    pub posted_at: DateTime<Utc>,
    pub depot_id: Uuid,
    pub depot_code: &'a str,
    pub piece: &'a str,
    pub label: &'a str,
    pub source_type: &'a str,
    pub source_id: &'a str,
}

pub async fn insert_entry(
    conn: &mut PgConnection,
    e: NewJournalEntry<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO journal_entries (id, period, journal, year, seq, number, entry_date, posted_at, \
                                      depot_id, depot_code, piece, label, source_type, source_id) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)",
    )
    .bind(e.id)
    .bind(e.period)
    .bind(e.journal)
    .bind(e.year)
    .bind(e.seq)
    .bind(e.number)
    .bind(e.entry_date)
    .bind(e.posted_at)
    .bind(e.depot_id)
    .bind(e.depot_code)
    .bind(e.piece)
    .bind(e.label)
    .bind(e.source_type)
    .bind(e.source_id)
    .execute(conn)
    .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn insert_line(
    conn: &mut PgConnection,
    entry_id: Uuid,
    line_no: i32,
    account_number: &str,
    account_label: &str,
    auxiliary: Option<&str>,
    label: &str,
    debit: Decimal,
    credit: Decimal,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO journal_lines (entry_id, line_no, account_number, account_label, auxiliary, \
                                    label, debit, credit) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(entry_id)
    .bind(line_no)
    .bind(account_number)
    .bind(account_label)
    .bind(auxiliary)
    .bind(label)
    .bind(debit)
    .bind(credit)
    .execute(conn)
    .await?;
    Ok(())
}

/// Écritures figées d'un mois, dans l'ordre chronologique du brouillard d'origine.
pub async fn frozen_entries(
    conn: &mut PgConnection,
    first: NaiveDate,
) -> Result<Vec<FrozenEntry>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, journal, number, entry_date, depot_id, depot_code, piece, label, source_type, \
                source_id \
         FROM journal_entries WHERE period = $1 \
         ORDER BY posted_at, \
                  CASE journal WHEN 'AN' THEN 0 WHEN 'VE' THEN 1 WHEN 'AC' THEN 2 \
                               WHEN 'CA' THEN 3 WHEN 'BQ' THEN 4 ELSE 5 END, \
                  source_type, source_id",
    )
    .bind(first)
    .fetch_all(conn)
    .await
}

pub async fn frozen_lines(
    conn: &mut PgConnection,
    first: NaiveDate,
) -> Result<Vec<FrozenLine>, sqlx::Error> {
    sqlx::query_as(
        "SELECT l.entry_id, l.account_number, l.account_label, l.auxiliary, l.label, l.debit, l.credit \
         FROM journal_lines l JOIN journal_entries e ON e.id = l.entry_id \
         WHERE e.period = $1 ORDER BY l.entry_id, l.line_no",
    )
    .bind(first)
    .fetch_all(conn)
    .await
}

pub async fn user_name(conn: &mut PgConnection, id: Uuid) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT full_name FROM users WHERE id = $1")
        .bind(id)
        .fetch_optional(conn)
        .await
}

/// Un auxiliaire figure-t-il dans une écriture figée sur les comptes `prefix%` (`41` clients,
/// `40` fournisseurs) ? Comparaison exacte : l'auxiliaire est le code au moment de l'écriture.
pub async fn auxiliary_frozen(
    conn: &mut PgConnection,
    prefix: &'static str,
    code: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM journal_lines \
                        WHERE account_number LIKE $1 || '%' AND auxiliary = $2)",
    )
    .bind(prefix)
    .bind(code)
    .fetch_one(conn)
    .await
}

/// Soldes métier de tous les clients et fournisseurs (`kind` = `customer` | `supplier`).
pub async fn party_balances(conn: &mut PgConnection) -> Result<Vec<PartyBalance>, sqlx::Error> {
    sqlx::query_as(
        "SELECT 'customer' AS kind, code, name, balance FROM customers \
         UNION ALL \
         SELECT 'supplier' AS kind, code, name, balance FROM suppliers",
    )
    .fetch_all(conn)
    .await
}

/// Sessions closes dans `[start, end[` avec un excédent déclaré.
pub async fn cash_surpluses(
    conn: &mut PgConnection,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
) -> Result<Vec<CashSurplusView>, sqlx::Error> {
    sqlx::query_as(
        "SELECT s.id AS cash_session_id, d.code AS depot_code, u.full_name AS user_name, \
                s.closed_at, s.difference, s.closing_note \
         FROM cash_sessions s JOIN depots d ON d.id = s.depot_id JOIN users u ON u.id = s.user_id \
         WHERE s.status = 'closed' AND s.difference > 0 AND s.closed_at >= $1 AND s.closed_at < $2 \
         ORDER BY s.closed_at, s.id",
    )
    .bind(start)
    .bind(end)
    .fetch_all(conn)
    .await
}

/// Lignes de ventes hors ligne du mois vendues au-delà du stock disponible.
pub async fn offline_shortages(
    conn: &mut PgConnection,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
) -> Result<Vec<OfflineShortageView>, sqlx::Error> {
    sqlx::query_as(
        "SELECT s.id AS sale_id, s.number AS sale_number, s.offline_ref, p.name AS product_name, \
                l.shortage_base \
         FROM sale_lines l JOIN sales s ON s.id = l.sale_id JOIN products p ON p.id = l.product_id \
         WHERE s.is_offline AND l.shortage_base > 0 AND s.created_at >= $1 AND s.created_at < $2 \
         ORDER BY s.created_at, s.id, l.line_no",
    )
    .bind(start)
    .bind(end)
    .fetch_all(conn)
    .await
}

// ─── Reprise des données (journal AN) ──────────────────────────────────────────────────────

/// Reprise portant des soldes (clients, fournisseurs, stock) enregistrée dans le mois.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ImportSource {
    pub id: uuid::Uuid,
    pub kind: String,
    pub depot_id: uuid::Uuid,
    pub created_at: DateTime<Utc>,
    pub created_date: NaiveDate,
}

pub async fn imports_in_period(
    conn: &mut PgConnection,
    tz: &str,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
) -> Result<Vec<ImportSource>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, kind, depot_id, created_at, (created_at AT TIME ZONE $1)::date AS created_date \
         FROM data_imports \
         WHERE kind IN ('customers', 'suppliers', 'stock') AND depot_id IS NOT NULL \
           AND created_at >= $2 AND created_at < $3 \
         ORDER BY created_at, id",
    )
    .bind(tz)
    .bind(start)
    .bind(end)
    .fetch_all(conn)
    .await
}

/// Soldes d'ouverture clients d'une reprise : (code client actuel, montant signé).
pub async fn opening_customer_entries(
    conn: &mut PgConnection,
    import_id: &str,
) -> Result<Vec<(String, Decimal)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT c.code, l.amount FROM customer_ledger l JOIN customers c ON c.id = l.customer_id \
         WHERE l.entry_type = 'opening' AND l.reference_type = 'import' AND l.reference_id = $1 \
         ORDER BY c.code, l.id",
    )
    .bind(import_id)
    .fetch_all(conn)
    .await
}

/// Soldes d'ouverture fournisseurs d'une reprise : (code fournisseur actuel, montant signé).
pub async fn opening_supplier_entries(
    conn: &mut PgConnection,
    import_id: &str,
) -> Result<Vec<(String, Decimal)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT s.code, l.amount FROM supplier_ledger l JOIN suppliers s ON s.id = l.supplier_id \
         WHERE l.entry_type = 'opening' AND l.reference_type = 'import' AND l.reference_id = $1 \
         ORDER BY s.code, l.id",
    )
    .bind(import_id)
    .fetch_all(conn)
    .await
}

/// Valeur du stock repris par une reprise (Σ des entrées `opening`).
pub async fn opening_stock_value(
    conn: &mut PgConnection,
    import_id: &str,
) -> Result<Decimal, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT COALESCE(SUM(value_delta), 0) FROM stock_movements \
         WHERE movement_type = 'opening' AND reference_type = 'import' AND reference_id = $1",
    )
    .bind(import_id)
    .fetch_one(conn)
    .await
}
