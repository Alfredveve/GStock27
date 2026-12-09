use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::models::purchase_order::{OrderReceipt, PurchaseOrder, PurchaseOrderLine};

pub struct NewOrder<'a> {
    pub depot_id: Uuid,
    pub number: &'a str,
    pub supplier_id: Uuid,
    pub expected_date: Option<NaiveDate>,
    pub total: Decimal,
    pub notes: Option<&'a str>,
    pub user_id: Uuid,
}

pub async fn insert_order(conn: &mut PgConnection, o: NewOrder<'_>) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO purchase_orders (depot_id, number, supplier_id, expected_date, total, notes, \
                user_id) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id",
    )
    .bind(o.depot_id)
    .bind(o.number)
    .bind(o.supplier_id)
    .bind(o.expected_date)
    .bind(o.total)
    .bind(o.notes)
    .bind(o.user_id)
    .fetch_one(conn)
    .await
}

pub struct NewLine {
    pub purchase_order_id: Uuid,
    pub line_no: i32,
    pub product_id: Uuid,
    pub packaging_id: Uuid,
    pub quantity: i64,
    pub unit_cost: Decimal,
    pub line_total: Decimal,
}

pub async fn insert_line(conn: &mut PgConnection, l: NewLine) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO purchase_order_lines (purchase_order_id, line_no, product_id, packaging_id, \
                quantity, unit_cost, line_total) \
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(l.purchase_order_id)
    .bind(l.line_no)
    .bind(l.product_id)
    .bind(l.packaging_id)
    .bind(l.quantity)
    .bind(l.unit_cost)
    .bind(l.line_total)
    .execute(conn)
    .await
    .map(|_| ())
}

/// État verrouillé d'une commande (réception, solde, annulation).
#[derive(Debug, sqlx::FromRow)]
pub struct Locked {
    pub depot_id: Uuid,
    pub supplier_id: Uuid,
    pub status: String,
    pub number: String,
}

pub async fn lock(conn: &mut PgConnection, id: Uuid) -> Result<Option<Locked>, sqlx::Error> {
    sqlx::query_as::<_, Locked>(
        "SELECT depot_id, supplier_id, status, number FROM purchase_orders WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

/// Ajoute une quantité reçue ; 0 ligne modifiée si la ligne n'appartient pas à la commande
/// ou si le reliquat est insuffisant.
pub async fn add_received(
    conn: &mut PgConnection,
    order_id: Uuid,
    line_id: Uuid,
    quantity: i64,
) -> Result<u64, sqlx::Error> {
    sqlx::query(
        "UPDATE purchase_order_lines SET received_quantity = received_quantity + $3 \
         WHERE id = $2 AND purchase_order_id = $1 AND received_quantity + $3 <= quantity",
    )
    .bind(order_id)
    .bind(line_id)
    .bind(quantity)
    .execute(conn)
    .await
    .map(|r| r.rows_affected())
}

/// Statut après réception : `received` si plus aucun reliquat, sinon `partially_received`.
pub async fn refresh_status(conn: &mut PgConnection, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE purchase_orders SET status = CASE WHEN EXISTS ( \
                SELECT 1 FROM purchase_order_lines \
                WHERE purchase_order_id = $1 AND received_quantity < quantity) \
             THEN 'partially_received' ELSE 'received' END \
         WHERE id = $1",
    )
    .bind(id)
    .execute(conn)
    .await
    .map(|_| ())
}

/// Solde (`closed`) ou annulation (`cancelled`).
pub async fn mark_closed(
    conn: &mut PgConnection,
    id: Uuid,
    status: &'static str,
    user_id: Uuid,
    reason: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE purchase_orders SET status = $2, closed_by = $3, closed_at = now(), \
                close_reason = $4 \
         WHERE id = $1",
    )
    .bind(id)
    .bind(status)
    .bind(user_id)
    .bind(reason)
    .execute(conn)
    .await
    .map(|_| ())
}

pub async fn find(conn: &mut PgConnection, id: Uuid) -> Result<Option<PurchaseOrder>, sqlx::Error> {
    sqlx::query_as::<_, PurchaseOrder>(
        "SELECT o.id, o.depot_id, o.number, o.supplier_id, o.status, o.expected_date, o.total, \
                o.notes, o.user_id, o.closed_at, o.close_reason, o.created_at, o.updated_at, \
                s.name AS supplier_name, u.full_name AS user_name, x.full_name AS closed_by_name, \
                (SELECT count(*) FROM purchase_order_lines l \
                 WHERE l.purchase_order_id = o.id AND l.received_quantity < l.quantity) \
                    AS remaining_lines \
         FROM purchase_orders o \
         JOIN suppliers s ON s.id = o.supplier_id \
         JOIN users u ON u.id = o.user_id \
         LEFT JOIN users x ON x.id = o.closed_by \
         WHERE o.id = $1",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

pub async fn lines(
    conn: &mut PgConnection,
    order_id: Uuid,
) -> Result<Vec<PurchaseOrderLine>, sqlx::Error> {
    sqlx::query_as::<_, PurchaseOrderLine>(
        "SELECT l.id, l.line_no, l.product_id, l.packaging_id, l.quantity, l.received_quantity, \
                l.quantity - l.received_quantity AS remaining_quantity, l.unit_cost, l.line_total, \
                p.name AS product_name, k.name AS packaging_name, k.units_per_package \
         FROM purchase_order_lines l JOIN products p ON p.id = l.product_id \
         JOIN product_packagings k ON k.id = l.packaging_id \
         WHERE l.purchase_order_id = $1 ORDER BY l.line_no",
    )
    .bind(order_id)
    .fetch_all(conn)
    .await
}

pub async fn receipts(
    conn: &mut PgConnection,
    order_id: Uuid,
) -> Result<Vec<OrderReceipt>, sqlx::Error> {
    sqlx::query_as::<_, OrderReceipt>(
        "SELECT p.id, p.number, p.supplier_reference, p.total, u.full_name AS user_name, \
                p.created_at \
         FROM purchases p JOIN users u ON u.id = p.user_id \
         WHERE p.purchase_order_id = $1 ORDER BY p.created_at, p.id",
    )
    .bind(order_id)
    .fetch_all(conn)
    .await
}

pub struct OrderFilter {
    pub depot_id: Uuid,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    /// `pending` (open + partially_received) ou statut exact.
    pub status: Option<&'static str>,
    pub supplier_id: Option<Uuid>,
    pub q: Option<String>,
    pub limit: i64,
    pub offset: i64,
}

pub async fn list(db: &PgPool, f: OrderFilter) -> Result<Vec<PurchaseOrder>, sqlx::Error> {
    sqlx::query_as::<_, PurchaseOrder>(
        "SELECT o.id, o.depot_id, o.number, o.supplier_id, o.status, o.expected_date, o.total, \
                o.notes, o.user_id, o.closed_at, o.close_reason, o.created_at, o.updated_at, \
                s.name AS supplier_name, u.full_name AS user_name, x.full_name AS closed_by_name, \
                (SELECT count(*) FROM purchase_order_lines l \
                 WHERE l.purchase_order_id = o.id AND l.received_quantity < l.quantity) \
                    AS remaining_lines \
         FROM purchase_orders o \
         JOIN suppliers s ON s.id = o.supplier_id \
         JOIN users u ON u.id = o.user_id \
         LEFT JOIN users x ON x.id = o.closed_by \
         WHERE o.depot_id = $1 \
           AND ($2::timestamptz IS NULL OR o.created_at >= $2) \
           AND ($3::timestamptz IS NULL OR o.created_at < $3) \
           AND ($4::text IS NULL \
                OR ($4 = 'pending' AND o.status IN ('open', 'partially_received')) \
                OR o.status = $4) \
           AND ($5::uuid IS NULL OR o.supplier_id = $5) \
           AND ($6::text IS NULL OR strpos(lower(o.number), lower($6)) > 0) \
         ORDER BY o.created_at DESC, o.id DESC LIMIT $7 OFFSET $8",
    )
    .bind(f.depot_id)
    .bind(f.from)
    .bind(f.to)
    .bind(f.status)
    .bind(f.supplier_id)
    .bind(f.q)
    .bind(f.limit)
    .bind(f.offset)
    .fetch_all(db)
    .await
}
