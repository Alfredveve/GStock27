use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::models::treasury::{TreasuryAccount, TreasuryMovement};

/// Comptes visibles : tous (`depots` = None) ou banques + coffres des dépôts listés.
pub async fn list_accounts(
    conn: &mut PgConnection,
    depots: Option<&[Uuid]>,
) -> Result<Vec<TreasuryAccount>, sqlx::Error> {
    sqlx::query_as::<_, TreasuryAccount>(
        "SELECT a.id, a.kind, a.depot_id, d.code AS depot_code, a.name, a.bank_name, \
                a.account_number, a.balance, a.is_active, a.created_at, a.updated_at \
         FROM treasury_accounts a LEFT JOIN depots d ON d.id = a.depot_id \
         WHERE $1::uuid[] IS NULL OR a.kind = 'bank' OR a.depot_id = ANY($1) \
         ORDER BY a.kind DESC, d.code, a.name",
    )
    .bind(depots)
    .fetch_all(conn)
    .await
}

pub async fn find(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<TreasuryAccount>, sqlx::Error> {
    sqlx::query_as::<_, TreasuryAccount>(
        "SELECT a.id, a.kind, a.depot_id, d.code AS depot_code, a.name, a.bank_name, \
                a.account_number, a.balance, a.is_active, a.created_at, a.updated_at \
         FROM treasury_accounts a LEFT JOIN depots d ON d.id = a.depot_id WHERE a.id = $1",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

/// Verrouille le compte (`FOR UPDATE`) : (kind, depot_id, solde, actif).
pub async fn lock(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<(String, Option<Uuid>, Decimal, bool)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT kind, depot_id, balance, is_active FROM treasury_accounts WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

pub async fn safe_id(conn: &mut PgConnection, depot_id: Uuid) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM treasury_accounts WHERE kind = 'safe' AND depot_id = $1")
        .bind(depot_id)
        .fetch_optional(conn)
        .await
}

pub async fn insert_safe(
    conn: &mut PgConnection,
    depot_id: Uuid,
    code: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO treasury_accounts (kind, depot_id, name) VALUES ('safe', $1, 'Coffre ' || $2)",
    )
    .bind(depot_id)
    .bind(code)
    .execute(conn)
    .await
    .map(|_| ())
}

pub async fn insert_bank(
    conn: &mut PgConnection,
    name: &str,
    bank_name: Option<&str>,
    account_number: Option<&str>,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO treasury_accounts (kind, name, bank_name, account_number) \
         VALUES ('bank', $1, $2, $3) RETURNING id",
    )
    .bind(name)
    .bind(bank_name)
    .bind(account_number)
    .fetch_one(conn)
    .await
}

pub async fn update_account(
    conn: &mut PgConnection,
    id: Uuid,
    name: &str,
    bank_name: Option<&str>,
    account_number: Option<&str>,
    is_active: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE treasury_accounts SET name = $2, bank_name = $3, account_number = $4, \
                is_active = $5 WHERE id = $1",
    )
    .bind(id)
    .bind(name)
    .bind(bank_name)
    .bind(account_number)
    .bind(is_active)
    .execute(conn)
    .await
    .map(|_| ())
}

pub struct NewMovement<'a> {
    pub account_id: Uuid,
    pub movement_type: &'a str,
    pub amount: Decimal,
    pub balance_after: Decimal,
    pub reference_type: Option<&'a str>,
    pub reference_id: Option<&'a str>,
    pub transfer_id: Option<Uuid>,
    pub user_id: Uuid,
    pub reason: Option<&'a str>,
}

/// Écrit le mouvement et le nouveau solde (le compte doit être verrouillé).
pub async fn insert_movement(
    conn: &mut PgConnection,
    m: NewMovement<'_>,
) -> Result<i64, sqlx::Error> {
    sqlx::query("UPDATE treasury_accounts SET balance = $2 WHERE id = $1")
        .bind(m.account_id)
        .bind(m.balance_after)
        .execute(&mut *conn)
        .await?;
    sqlx::query_scalar(
        "INSERT INTO treasury_movements (account_id, movement_type, amount, balance_after, \
                reference_type, reference_id, transfer_id, user_id, reason) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) RETURNING id",
    )
    .bind(m.account_id)
    .bind(m.movement_type)
    .bind(m.amount)
    .bind(m.balance_after)
    .bind(m.reference_type)
    .bind(m.reference_id)
    .bind(m.transfer_id)
    .bind(m.user_id)
    .bind(m.reason)
    .fetch_one(conn)
    .await
}

/// Journal d'un compte, plus récent d'abord.
#[allow(clippy::too_many_arguments)]
pub async fn movements(
    conn: &mut PgConnection,
    account_id: Uuid,
    from: Option<DateTime<Utc>>,
    to: Option<DateTime<Utc>>,
    movement_type: Option<&str>,
    limit: i64,
    offset: i64,
) -> Result<Vec<TreasuryMovement>, sqlx::Error> {
    sqlx::query_as::<_, TreasuryMovement>(
        "SELECT m.id, m.account_id, m.movement_type, m.amount, m.balance_after, m.reference_type, \
                m.reference_id, m.transfer_id, m.user_id, u.full_name AS user_name, m.reason, \
                m.created_at \
         FROM treasury_movements m JOIN users u ON u.id = m.user_id \
         WHERE m.account_id = $1 \
           AND ($2::timestamptz IS NULL OR m.created_at >= $2) \
           AND ($3::timestamptz IS NULL OR m.created_at < $3) \
           AND ($4::text IS NULL OR m.movement_type = $4) \
         ORDER BY m.id DESC LIMIT $5 OFFSET $6",
    )
    .bind(account_id)
    .bind(from)
    .bind(to)
    .bind(movement_type)
    .bind(limit)
    .bind(offset)
    .fetch_all(conn)
    .await
}

/// Le compte a-t-il déjà un mouvement (reprise de solde refusée) ?
pub async fn has_movements(conn: &mut PgConnection, id: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM treasury_movements WHERE account_id = $1)")
        .bind(id)
        .fetch_one(conn)
        .await
}
