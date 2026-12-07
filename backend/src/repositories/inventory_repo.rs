use rust_decimal::Decimal;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::models::inventory::{Inventory, InventoryLine};

pub async fn insert(
    conn: &mut PgConnection,
    depot_id: Uuid,
    number: &str,
    notes: Option<&str>,
    user_id: Uuid,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO inventories (depot_id, number, notes, opened_by) \
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(depot_id)
    .bind(number)
    .bind(notes)
    .bind(user_id)
    .fetch_one(conn)
    .await
}

pub async fn find(conn: &mut PgConnection, id: Uuid) -> Result<Option<Inventory>, sqlx::Error> {
    sqlx::query_as::<_, Inventory>(
        "SELECT id, depot_id, number, status, notes, opened_by, opened_at, closed_by, closed_at, \
                close_reason, stock_operation_id, value_delta, created_at, updated_at, \
                (SELECT full_name FROM users u WHERE u.id = opened_by) AS opened_by_name, \
                (SELECT full_name FROM users u WHERE u.id = closed_by) AS closed_by_name \
         FROM inventories WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

/// Verrou de l'en-tête : sérialise saisies, validation et annulation.
pub async fn lock(conn: &mut PgConnection, id: Uuid) -> Result<Option<Inventory>, sqlx::Error> {
    sqlx::query_as::<_, Inventory>(
        "SELECT id, depot_id, number, status, notes, opened_by, opened_at, closed_by, closed_at, \
                close_reason, stock_operation_id, value_delta, created_at, updated_at, \
                (SELECT full_name FROM users u WHERE u.id = opened_by) AS opened_by_name, \
                (SELECT full_name FROM users u WHERE u.id = closed_by) AS closed_by_name \
         FROM inventories WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

pub async fn list(
    db: &PgPool,
    depot_id: Uuid,
    status: Option<&str>,
    limit: i64,
    offset: i64,
) -> Result<Vec<Inventory>, sqlx::Error> {
    sqlx::query_as::<_, Inventory>(
        "SELECT id, depot_id, number, status, notes, opened_by, opened_at, closed_by, closed_at, \
                close_reason, stock_operation_id, value_delta, created_at, updated_at, \
                (SELECT full_name FROM users u WHERE u.id = opened_by) AS opened_by_name, \
                (SELECT full_name FROM users u WHERE u.id = closed_by) AS closed_by_name \
         FROM inventories \
         WHERE depot_id = $1 AND ($2::text IS NULL OR status = $2) \
         ORDER BY created_at DESC, id DESC LIMIT $3 OFFSET $4",
    )
    .bind(depot_id)
    .bind(status)
    .bind(limit)
    .bind(offset)
    .fetch_all(db)
    .await
}

/// Solde physique courant d'un conditionnement dans un dépôt (0 si jamais mouvementé).
pub async fn current_balance(
    conn: &mut PgConnection,
    depot_id: Uuid,
    packaging_id: Uuid,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT COALESCE((SELECT quantity FROM stock_balances \
                          WHERE depot_id = $1 AND packaging_id = $2), 0)",
    )
    .bind(depot_id)
    .bind(packaging_id)
    .fetch_one(conn)
    .await
}

pub struct UpsertLine {
    pub inventory_id: Uuid,
    pub product_id: Uuid,
    pub packaging_id: Uuid,
    pub expected_quantity: i64,
    pub counted_quantity: i64,
    pub unit_cost: Option<Decimal>,
    pub counted_by: Uuid,
}

/// Saisie ou ressaisie : le théorique est re-figé au moment du nouveau comptage.
pub async fn upsert_line(conn: &mut PgConnection, l: UpsertLine) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO inventory_lines (inventory_id, product_id, packaging_id, expected_quantity, \
                counted_quantity, unit_cost, counted_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) \
         ON CONFLICT (inventory_id, packaging_id) DO UPDATE SET \
                expected_quantity = EXCLUDED.expected_quantity, \
                counted_quantity = EXCLUDED.counted_quantity, \
                unit_cost = EXCLUDED.unit_cost, \
                counted_by = EXCLUDED.counted_by",
    )
    .bind(l.inventory_id)
    .bind(l.product_id)
    .bind(l.packaging_id)
    .bind(l.expected_quantity)
    .bind(l.counted_quantity)
    .bind(l.unit_cost)
    .bind(l.counted_by)
    .execute(conn)
    .await
    .map(|_| ())
}

pub async fn lines(
    conn: &mut PgConnection,
    inventory_id: Uuid,
) -> Result<Vec<InventoryLine>, sqlx::Error> {
    sqlx::query_as::<_, InventoryLine>(
        "SELECT l.id, l.inventory_id, l.product_id, l.packaging_id, l.expected_quantity, \
                l.counted_quantity, l.unit_cost, l.value_delta, l.counted_by, l.updated_at, \
                p.name AS product_name, k.name AS packaging_name, k.units_per_package, \
                u.full_name AS counted_by_name \
         FROM inventory_lines l JOIN products p ON p.id = l.product_id \
         JOIN product_packagings k ON k.id = l.packaging_id JOIN users u ON u.id = l.counted_by \
         WHERE l.inventory_id = $1 ORDER BY l.product_id, l.packaging_id",
    )
    .bind(inventory_id)
    .fetch_all(conn)
    .await
}

pub async fn set_line_value(
    conn: &mut PgConnection,
    line_id: Uuid,
    value_delta: Decimal,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE inventory_lines SET value_delta = $2 WHERE id = $1")
        .bind(line_id)
        .bind(value_delta)
        .execute(conn)
        .await
        .map(|_| ())
}

pub async fn mark_validated(
    conn: &mut PgConnection,
    id: Uuid,
    user_id: Uuid,
    operation_id: Uuid,
    value_delta: Decimal,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE inventories SET status = 'validated', closed_by = $2, closed_at = now(), \
                stock_operation_id = $3, value_delta = $4 \
         WHERE id = $1",
    )
    .bind(id)
    .bind(user_id)
    .bind(operation_id)
    .bind(value_delta)
    .execute(conn)
    .await
    .map(|_| ())
}

pub async fn mark_cancelled(
    conn: &mut PgConnection,
    id: Uuid,
    user_id: Uuid,
    reason: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE inventories SET status = 'cancelled', closed_by = $2, closed_at = now(), \
                close_reason = $3 \
         WHERE id = $1",
    )
    .bind(id)
    .bind(user_id)
    .bind(reason)
    .execute(conn)
    .await
    .map(|_| ())
}
