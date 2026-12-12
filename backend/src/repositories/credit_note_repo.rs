use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde_json::Value;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::models::credit_note::{CreditNote, CreditNoteLine, CreditNoteRef};

pub struct NewCreditNote<'a> {
    pub depot_id: Uuid,
    pub number: &'a str,
    pub invoice_id: Uuid,
    pub sale_return_id: Uuid,
    pub customer_id: Uuid,
    pub issued_by: Uuid,
    pub seller: Value,
    pub buyer: Value,
    pub invoice_number: &'a str,
    pub return_number: &'a str,
    pub sale_number: &'a str,
    pub reason: &'a str,
    pub refund_method: &'a str,
    pub total: Decimal,
    pub currency_code: &'a str,
    pub currency_label: &'a str,
}

pub async fn insert(conn: &mut PgConnection, c: NewCreditNote<'_>) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO credit_notes (depot_id, number, invoice_id, sale_return_id, customer_id, \
                issued_by, seller, buyer, invoice_number, return_number, sale_number, reason, \
                refund_method, total, currency_code, currency_label) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16) RETURNING id",
    )
    .bind(c.depot_id)
    .bind(c.number)
    .bind(c.invoice_id)
    .bind(c.sale_return_id)
    .bind(c.customer_id)
    .bind(c.issued_by)
    .bind(c.seller)
    .bind(c.buyer)
    .bind(c.invoice_number)
    .bind(c.return_number)
    .bind(c.sale_number)
    .bind(c.reason)
    .bind(c.refund_method)
    .bind(c.total)
    .bind(c.currency_code)
    .bind(c.currency_label)
    .fetch_one(conn)
    .await
}

pub async fn insert_line(
    conn: &mut PgConnection,
    credit_note_id: Uuid,
    l: &CreditNoteLine,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO credit_note_lines (credit_note_id, line_no, product_name, packaging_name, \
                quantity, unit_price, amount) \
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(credit_note_id)
    .bind(l.line_no)
    .bind(&l.product_name)
    .bind(&l.packaging_name)
    .bind(l.quantity)
    .bind(l.unit_price)
    .bind(l.amount)
    .execute(conn)
    .await
    .map(|_| ())
}

pub async fn find(conn: &mut PgConnection, id: Uuid) -> Result<Option<CreditNote>, sqlx::Error> {
    sqlx::query_as::<_, CreditNote>(
        "SELECT c.id, c.depot_id, c.number, c.invoice_id, c.sale_return_id, c.customer_id, \
                c.issued_by, c.issued_at, c.seller, c.buyer, c.invoice_number, c.return_number, \
                c.sale_number, c.reason, c.refund_method, c.total, c.currency_code, c.currency_label, u.full_name AS issued_by_name, sr.sale_id \
         FROM credit_notes c JOIN users u ON u.id = c.issued_by \
         JOIN sale_returns sr ON sr.id = c.sale_return_id WHERE c.id = $1",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

pub async fn lines(
    conn: &mut PgConnection,
    credit_note_id: Uuid,
) -> Result<Vec<CreditNoteLine>, sqlx::Error> {
    sqlx::query_as::<_, CreditNoteLine>(
        "SELECT line_no, product_name, packaging_name, quantity, unit_price, amount \
         FROM credit_note_lines WHERE credit_note_id = $1 ORDER BY line_no",
    )
    .bind(credit_note_id)
    .fetch_all(conn)
    .await
}

/// Avoirs d'une facture (plus anciens d'abord).
pub async fn refs_for_invoice(
    conn: &mut PgConnection,
    invoice_id: Uuid,
) -> Result<Vec<CreditNoteRef>, sqlx::Error> {
    sqlx::query_as::<_, CreditNoteRef>(
        "SELECT id, number, issued_at, total FROM credit_notes \
         WHERE invoice_id = $1 ORDER BY issued_at, id",
    )
    .bind(invoice_id)
    .fetch_all(conn)
    .await
}

pub struct CreditNoteFilter {
    pub depot_id: Uuid,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    pub customer_id: Option<Uuid>,
    pub q: Option<String>,
    pub limit: i64,
    pub offset: i64,
}

pub async fn list(db: &PgPool, f: CreditNoteFilter) -> Result<Vec<CreditNote>, sqlx::Error> {
    sqlx::query_as::<_, CreditNote>(
        "SELECT c.id, c.depot_id, c.number, c.invoice_id, c.sale_return_id, c.customer_id, \
                c.issued_by, c.issued_at, c.seller, c.buyer, c.invoice_number, c.return_number, \
                c.sale_number, c.reason, c.refund_method, c.total, c.currency_code, c.currency_label, u.full_name AS issued_by_name, sr.sale_id \
         FROM credit_notes c JOIN users u ON u.id = c.issued_by \
         JOIN sale_returns sr ON sr.id = c.sale_return_id \
         WHERE c.depot_id = $1 \
           AND ($2::timestamptz IS NULL OR c.issued_at >= $2) \
           AND ($3::timestamptz IS NULL OR c.issued_at < $3) \
           AND ($4::uuid IS NULL OR c.customer_id = $4) \
           AND ($5::text IS NULL OR strpos(lower(c.number), lower($5)) > 0 \
                OR strpos(lower(c.invoice_number), lower($5)) > 0 \
                OR strpos(lower(c.return_number), lower($5)) > 0) \
         ORDER BY c.issued_at DESC, c.id DESC LIMIT $6 OFFSET $7",
    )
    .bind(f.depot_id)
    .bind(f.from)
    .bind(f.to)
    .bind(f.customer_id)
    .bind(f.q)
    .bind(f.limit)
    .bind(f.offset)
    .fetch_all(db)
    .await
}
