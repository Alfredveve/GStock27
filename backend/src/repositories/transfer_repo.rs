use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::models::transfer::{Transfer, TransferLine};

pub struct NewTransfer<'a> {
    pub number: &'a str,
    pub source_depot_id: Uuid,
    pub dest_depot_id: Uuid,
    pub user_id: Uuid,
    pub stock_operation_id: Uuid,
    pub notes: Option<&'a str>,
}

/// Insère l'en-tête (valeur à 0, fixée par `set_total_value` une fois les lignes écrites).
pub async fn insert(conn: &mut PgConnection, t: NewTransfer<'_>) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO stock_transfers (number, source_depot_id, dest_depot_id, total_value, \
                user_id, stock_operation_id, notes) \
         VALUES ($1, $2, $3, 0, $4, $5, $6) RETURNING id",
    )
    .bind(t.number)
    .bind(t.source_depot_id)
    .bind(t.dest_depot_id)
    .bind(t.user_id)
    .bind(t.stock_operation_id)
    .bind(t.notes)
    .fetch_one(conn)
    .await
}

pub async fn set_total_value(
    conn: &mut PgConnection,
    id: Uuid,
    total: Decimal,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE stock_transfers SET total_value = $2 WHERE id = $1")
        .bind(id)
        .bind(total)
        .execute(conn)
        .await
        .map(|_| ())
}

pub struct NewLine {
    pub transfer_id: Uuid,
    pub line_no: i32,
    pub product_id: Uuid,
    pub packaging_id: Uuid,
    pub quantity: i64,
    pub quantity_base: i64,
    pub value: Decimal,
}

pub async fn insert_line(conn: &mut PgConnection, l: NewLine) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO stock_transfer_lines (transfer_id, line_no, product_id, packaging_id, \
                quantity, quantity_base, value) \
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(l.transfer_id)
    .bind(l.line_no)
    .bind(l.product_id)
    .bind(l.packaging_id)
    .bind(l.quantity)
    .bind(l.quantity_base)
    .bind(l.value)
    .execute(conn)
    .await
    .map(|_| ())
}

pub async fn find(conn: &mut PgConnection, id: Uuid) -> Result<Option<Transfer>, sqlx::Error> {
    sqlx::query_as::<_, Transfer>(
        "SELECT id, number, source_depot_id, dest_depot_id, status, total_value, user_id, \
                stock_operation_id, notes, created_at, updated_at, \
                (SELECT full_name FROM users u WHERE u.id = user_id) AS user_name \
         FROM stock_transfers WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

pub async fn lines(
    conn: &mut PgConnection,
    transfer_id: Uuid,
) -> Result<Vec<TransferLine>, sqlx::Error> {
    sqlx::query_as::<_, TransferLine>(
        "SELECT l.id, l.transfer_id, l.line_no, l.product_id, l.packaging_id, l.quantity, \
                l.quantity_base, l.value, p.name AS product_name, k.name AS packaging_name \
         FROM stock_transfer_lines l JOIN products p ON p.id = l.product_id \
         JOIN product_packagings k ON k.id = l.packaging_id \
         WHERE l.transfer_id = $1 ORDER BY l.line_no",
    )
    .bind(transfer_id)
    .fetch_all(conn)
    .await
}

pub struct TransferFilter {
    pub depot_id: Uuid,
    pub outgoing: bool,
    pub incoming: bool,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    pub limit: i64,
    pub offset: i64,
}

pub async fn list(db: &PgPool, f: TransferFilter) -> Result<Vec<Transfer>, sqlx::Error> {
    sqlx::query_as::<_, Transfer>(
        "SELECT id, number, source_depot_id, dest_depot_id, status, total_value, user_id, \
                stock_operation_id, notes, created_at, updated_at, \
                (SELECT full_name FROM users u WHERE u.id = user_id) AS user_name \
         FROM stock_transfers \
         WHERE (($2 AND source_depot_id = $1) OR ($3 AND dest_depot_id = $1)) \
           AND ($4::timestamptz IS NULL OR created_at >= $4) \
           AND ($5::timestamptz IS NULL OR created_at < $5) \
         ORDER BY created_at DESC, id DESC LIMIT $6 OFFSET $7",
    )
    .bind(f.depot_id)
    .bind(f.outgoing)
    .bind(f.incoming)
    .bind(f.from)
    .bind(f.to)
    .bind(f.limit)
    .bind(f.offset)
    .fetch_all(db)
    .await
}
