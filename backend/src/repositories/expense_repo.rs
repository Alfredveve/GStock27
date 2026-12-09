use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::models::expense::{CategoryTotal, ExpenseCategory, ExpenseView};

pub async fn categories(conn: &mut PgConnection) -> Result<Vec<ExpenseCategory>, sqlx::Error> {
    sqlx::query_as::<_, ExpenseCategory>(
        "SELECT id, name, is_active, created_at, updated_at FROM expense_categories ORDER BY name",
    )
    .fetch_all(conn)
    .await
}

pub async fn category(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<ExpenseCategory>, sqlx::Error> {
    sqlx::query_as::<_, ExpenseCategory>(
        "SELECT id, name, is_active, created_at, updated_at FROM expense_categories WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

pub async fn insert_category(conn: &mut PgConnection, name: &str) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar("INSERT INTO expense_categories (name) VALUES ($1) RETURNING id")
        .bind(name)
        .fetch_one(conn)
        .await
}

pub async fn update_category(
    conn: &mut PgConnection,
    id: Uuid,
    name: &str,
    is_active: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE expense_categories SET name = $2, is_active = $3 WHERE id = $1")
        .bind(id)
        .bind(name)
        .bind(is_active)
        .execute(conn)
        .await
        .map(|_| ())
}

pub struct NewExpense<'a> {
    pub id: Uuid,
    pub number: &'a str,
    pub depot_id: Uuid,
    pub account_id: Uuid,
    pub category_id: Uuid,
    pub amount: Decimal,
    pub payee: &'a str,
    pub reason: &'a str,
    pub receipt_ref: Option<&'a str>,
    pub user_id: Uuid,
}

pub async fn insert(conn: &mut PgConnection, e: NewExpense<'_>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO expenses (id, number, depot_id, account_id, category_id, amount, payee, \
                reason, receipt_ref, user_id) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
    )
    .bind(e.id)
    .bind(e.number)
    .bind(e.depot_id)
    .bind(e.account_id)
    .bind(e.category_id)
    .bind(e.amount)
    .bind(e.payee)
    .bind(e.reason)
    .bind(e.receipt_ref)
    .bind(e.user_id)
    .execute(conn)
    .await
    .map(|_| ())
}

/// Verrouille la dépense : (dépôt, compte, montant, statut).
pub async fn lock(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<(Uuid, Uuid, Decimal, String)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT depot_id, account_id, amount, status FROM expenses WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

pub async fn cancel(
    conn: &mut PgConnection,
    id: Uuid,
    by: Uuid,
    reason: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE expenses SET status = 'cancelled', cancelled_at = now(), cancelled_by = $2, \
                cancel_reason = $3 WHERE id = $1",
    )
    .bind(id)
    .bind(by)
    .bind(reason)
    .execute(conn)
    .await
    .map(|_| ())
}

pub async fn find(conn: &mut PgConnection, id: Uuid) -> Result<Option<ExpenseView>, sqlx::Error> {
    sqlx::query_as::<_, ExpenseView>(
        "SELECT e.id, e.number, e.depot_id, e.account_id, a.name AS account_name, e.category_id, \
                c.name AS category_name, e.amount, e.payee, e.reason, e.receipt_ref, e.user_id, \
                u.full_name AS user_name, e.status, e.cancelled_at, e.cancelled_by, \
                cu.full_name AS cancelled_by_name, e.cancel_reason, e.created_at \
         FROM expenses e \
         JOIN treasury_accounts a ON a.id = e.account_id \
         JOIN expense_categories c ON c.id = e.category_id \
         JOIN users u ON u.id = e.user_id \
         LEFT JOIN users cu ON cu.id = e.cancelled_by \
         WHERE e.id = $1",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn list(
    conn: &mut PgConnection,
    depot_id: Uuid,
    category_id: Option<Uuid>,
    q: Option<&str>,
    from: Option<DateTime<Utc>>,
    to: Option<DateTime<Utc>>,
    status: Option<&str>,
    limit: i64,
    offset: i64,
) -> Result<Vec<ExpenseView>, sqlx::Error> {
    sqlx::query_as::<_, ExpenseView>(
        "SELECT e.id, e.number, e.depot_id, e.account_id, a.name AS account_name, e.category_id, \
                c.name AS category_name, e.amount, e.payee, e.reason, e.receipt_ref, e.user_id, \
                u.full_name AS user_name, e.status, e.cancelled_at, e.cancelled_by, \
                cu.full_name AS cancelled_by_name, e.cancel_reason, e.created_at \
         FROM expenses e \
         JOIN treasury_accounts a ON a.id = e.account_id \
         JOIN expense_categories c ON c.id = e.category_id \
         JOIN users u ON u.id = e.user_id \
         LEFT JOIN users cu ON cu.id = e.cancelled_by \
         WHERE e.depot_id = $1 \
           AND ($2::uuid IS NULL OR e.category_id = $2) \
           AND ($3::text IS NULL OR e.number ILIKE '%' || $3 || '%' OR e.payee ILIKE '%' || $3 || '%' \
                OR e.reason ILIKE '%' || $3 || '%') \
           AND ($4::timestamptz IS NULL OR e.created_at >= $4) \
           AND ($5::timestamptz IS NULL OR e.created_at < $5) \
           AND ($6::text IS NULL OR e.status = $6) \
         ORDER BY e.created_at DESC, e.number DESC LIMIT $7 OFFSET $8",
    )
    .bind(depot_id)
    .bind(category_id)
    .bind(q)
    .bind(from)
    .bind(to)
    .bind(status)
    .bind(limit)
    .bind(offset)
    .fetch_all(conn)
    .await
}

/// Totaux par catégorie des dépenses actives d'une période.
pub async fn summary(
    conn: &mut PgConnection,
    depot_id: Uuid,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
) -> Result<Vec<CategoryTotal>, sqlx::Error> {
    sqlx::query_as::<_, CategoryTotal>(
        "SELECT c.id AS category_id, c.name AS category_name, count(*) AS count, \
                sum(e.amount) AS total \
         FROM expenses e JOIN expense_categories c ON c.id = e.category_id \
         WHERE e.depot_id = $1 AND e.status = 'active' AND e.created_at >= $2 AND e.created_at < $3 \
         GROUP BY c.id, c.name ORDER BY total DESC, c.name",
    )
    .bind(depot_id)
    .bind(from)
    .bind(to)
    .fetch_all(conn)
    .await
}

/// Début du mois courant et début du mois suivant, en UTC, dans le fuseau métier.
pub async fn current_month(
    conn: &mut PgConnection,
    tz: &str,
) -> Result<(DateTime<Utc>, DateTime<Utc>), sqlx::Error> {
    sqlx::query_as(
        "SELECT date_trunc('month', now() AT TIME ZONE $1) AT TIME ZONE $1, \
                (date_trunc('month', now() AT TIME ZONE $1) + interval '1 month') AT TIME ZONE $1",
    )
    .bind(tz)
    .fetch_one(conn)
    .await
}
