use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::models::quote::{Quote, QuoteLine};

pub struct NewQuote<'a> {
    pub depot_id: Uuid,
    pub number: &'a str,
    pub user_id: Uuid,
    pub customer_id: Option<Uuid>,
    pub price_type: &'a str,
    pub valid_until: NaiveDate,
    pub subtotal: Decimal,
    pub discount_total: Decimal,
    pub total: Decimal,
    pub notes: Option<&'a str>,
}

pub async fn insert(conn: &mut PgConnection, q: NewQuote<'_>) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO quotes (depot_id, number, user_id, customer_id, price_type, valid_until, \
                subtotal, discount_total, total, notes) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) RETURNING id",
    )
    .bind(q.depot_id)
    .bind(q.number)
    .bind(q.user_id)
    .bind(q.customer_id)
    .bind(q.price_type)
    .bind(q.valid_until)
    .bind(q.subtotal)
    .bind(q.discount_total)
    .bind(q.total)
    .bind(q.notes)
    .fetch_one(conn)
    .await
}

pub struct NewLine {
    pub quote_id: Uuid,
    pub line_no: i32,
    pub product_id: Uuid,
    pub packaging_id: Uuid,
    pub quantity: i64,
    pub unit_price: Decimal,
    pub discount: Decimal,
    pub line_total: Decimal,
}

pub async fn insert_line(conn: &mut PgConnection, l: NewLine) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO quote_lines (quote_id, line_no, product_id, packaging_id, quantity, \
                unit_price, discount, line_total) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(l.quote_id)
    .bind(l.line_no)
    .bind(l.product_id)
    .bind(l.packaging_id)
    .bind(l.quantity)
    .bind(l.unit_price)
    .bind(l.discount)
    .bind(l.line_total)
    .execute(conn)
    .await
    .map(|_| ())
}

/// État verrouillé d'un devis (transformation / annulation).
#[derive(Debug, sqlx::FromRow)]
pub struct Locked {
    pub depot_id: Uuid,
    pub status: String,
    pub customer_id: Option<Uuid>,
    pub price_type: String,
    pub expired: bool,
}

pub async fn lock(conn: &mut PgConnection, id: Uuid) -> Result<Option<Locked>, sqlx::Error> {
    sqlx::query_as::<_, Locked>(
        "SELECT depot_id, status, customer_id, price_type, valid_until < CURRENT_DATE AS expired \
         FROM quotes WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

pub async fn mark_converted(
    conn: &mut PgConnection,
    id: Uuid,
    sale_id: Uuid,
    user_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE quotes SET status = 'converted', sale_id = $2, closed_by = $3, closed_at = now() \
         WHERE id = $1 AND status = 'open'",
    )
    .bind(id)
    .bind(sale_id)
    .bind(user_id)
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
        "UPDATE quotes SET status = 'cancelled', cancel_reason = $3, closed_by = $2, \
                closed_at = now() \
         WHERE id = $1 AND status = 'open'",
    )
    .bind(id)
    .bind(user_id)
    .bind(reason)
    .execute(conn)
    .await
    .map(|_| ())
}

pub async fn find(conn: &mut PgConnection, id: Uuid) -> Result<Option<Quote>, sqlx::Error> {
    sqlx::query_as::<_, Quote>(
        "SELECT q.id, q.depot_id, q.number, q.user_id, q.customer_id, q.price_type, q.status, \
                q.valid_until, q.subtotal, q.discount_total, q.total, q.notes, q.sale_id, \
                q.closed_at, q.cancel_reason, q.created_at, q.updated_at, \
                (q.status = 'open' AND q.valid_until < CURRENT_DATE) AS expired, \
                u.full_name AS user_name, c.name AS customer_name, \
                x.full_name AS closed_by_name, s.number AS sale_number \
         FROM quotes q \
         JOIN users u ON u.id = q.user_id \
         LEFT JOIN customers c ON c.id = q.customer_id \
         LEFT JOIN users x ON x.id = q.closed_by \
         LEFT JOIN sales s ON s.id = q.sale_id \
         WHERE q.id = $1",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

pub async fn lines(conn: &mut PgConnection, quote_id: Uuid) -> Result<Vec<QuoteLine>, sqlx::Error> {
    sqlx::query_as::<_, QuoteLine>(
        "SELECT l.id, l.line_no, l.product_id, l.packaging_id, l.quantity, l.unit_price, \
                l.discount, l.line_total, p.name AS product_name, k.name AS packaging_name, \
                k.units_per_package \
         FROM quote_lines l JOIN products p ON p.id = l.product_id \
         JOIN product_packagings k ON k.id = l.packaging_id \
         WHERE l.quote_id = $1 ORDER BY l.line_no",
    )
    .bind(quote_id)
    .fetch_all(conn)
    .await
}

pub struct QuoteFilter {
    pub depot_id: Uuid,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    /// `open` | `converted` | `cancelled` | `expired`.
    pub status: Option<&'static str>,
    pub customer_id: Option<Uuid>,
    pub q: Option<String>,
    pub limit: i64,
    pub offset: i64,
}

pub async fn list(db: &PgPool, f: QuoteFilter) -> Result<Vec<Quote>, sqlx::Error> {
    sqlx::query_as::<_, Quote>(
        "SELECT q.id, q.depot_id, q.number, q.user_id, q.customer_id, q.price_type, q.status, \
                q.valid_until, q.subtotal, q.discount_total, q.total, q.notes, q.sale_id, \
                q.closed_at, q.cancel_reason, q.created_at, q.updated_at, \
                (q.status = 'open' AND q.valid_until < CURRENT_DATE) AS expired, \
                u.full_name AS user_name, c.name AS customer_name, \
                x.full_name AS closed_by_name, s.number AS sale_number \
         FROM quotes q \
         JOIN users u ON u.id = q.user_id \
         LEFT JOIN customers c ON c.id = q.customer_id \
         LEFT JOIN users x ON x.id = q.closed_by \
         LEFT JOIN sales s ON s.id = q.sale_id \
         WHERE q.depot_id = $1 \
           AND ($2::timestamptz IS NULL OR q.created_at >= $2) \
           AND ($3::timestamptz IS NULL OR q.created_at < $3) \
           AND ($4::text IS NULL \
                OR ($4 = 'expired' AND q.status = 'open' AND q.valid_until < CURRENT_DATE) \
                OR ($4 = 'open' AND q.status = 'open' AND q.valid_until >= CURRENT_DATE) \
                OR ($4 IN ('converted', 'cancelled') AND q.status = $4)) \
           AND ($5::uuid IS NULL OR q.customer_id = $5) \
           AND ($6::text IS NULL OR strpos(lower(q.number), lower($6)) > 0) \
         ORDER BY q.created_at DESC, q.id DESC LIMIT $7 OFFSET $8",
    )
    .bind(f.depot_id)
    .bind(f.from)
    .bind(f.to)
    .bind(f.status)
    .bind(f.customer_id)
    .bind(f.q)
    .bind(f.limit)
    .bind(f.offset)
    .fetch_all(db)
    .await
}
