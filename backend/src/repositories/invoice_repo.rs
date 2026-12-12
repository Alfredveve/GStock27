use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde_json::Value;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::models::invoice::{Invoice, InvoiceLine};

pub struct NewInvoice<'a> {
    pub depot_id: Uuid,
    pub number: &'a str,
    pub sale_id: Uuid,
    pub customer_id: Uuid,
    pub issued_by: Uuid,
    pub seller: Value,
    pub buyer: Value,
    pub sale_number: &'a str,
    pub sale_date: DateTime<Utc>,
    pub price_type: &'a str,
    pub subtotal: Decimal,
    pub discount_total: Decimal,
    pub total: Decimal,
    pub deposit_total: Decimal,
    pub paid_total: Decimal,
    pub change_due: Decimal,
    pub credit_total: Decimal,
    pub payments: Value,
    pub currency_code: &'a str,
    pub currency_label: &'a str,
}

pub async fn insert(conn: &mut PgConnection, i: NewInvoice<'_>) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO invoices (depot_id, number, sale_id, customer_id, issued_by, seller, buyer, \
                sale_number, sale_date, price_type, subtotal, discount_total, total, \
                deposit_total, paid_total, change_due, credit_total, payments, currency_code, currency_label) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20) \
         RETURNING id",
    )
    .bind(i.depot_id)
    .bind(i.number)
    .bind(i.sale_id)
    .bind(i.customer_id)
    .bind(i.issued_by)
    .bind(i.seller)
    .bind(i.buyer)
    .bind(i.sale_number)
    .bind(i.sale_date)
    .bind(i.price_type)
    .bind(i.subtotal)
    .bind(i.discount_total)
    .bind(i.total)
    .bind(i.deposit_total)
    .bind(i.paid_total)
    .bind(i.change_due)
    .bind(i.credit_total)
    .bind(i.payments)
    .bind(i.currency_code)
    .bind(i.currency_label)
    .fetch_one(conn)
    .await
}

pub async fn insert_line(
    conn: &mut PgConnection,
    invoice_id: Uuid,
    l: &InvoiceLine,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO invoice_lines (invoice_id, line_no, product_name, packaging_name, quantity, \
                unit_price, discount, line_total) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(invoice_id)
    .bind(l.line_no)
    .bind(&l.product_name)
    .bind(&l.packaging_name)
    .bind(l.quantity)
    .bind(l.unit_price)
    .bind(l.discount)
    .bind(l.line_total)
    .execute(conn)
    .await
    .map(|_| ())
}

pub async fn find(conn: &mut PgConnection, id: Uuid) -> Result<Option<Invoice>, sqlx::Error> {
    sqlx::query_as::<_, Invoice>(
        "SELECT i.id, i.depot_id, i.number, i.sale_id, i.customer_id, i.issued_by, i.issued_at, \
                i.seller, i.buyer, i.sale_number, i.sale_date, i.price_type, i.subtotal, \
                i.discount_total, i.total, i.deposit_total, i.paid_total, i.change_due, \
                i.credit_total, i.payments, i.currency_code, i.currency_label, u.full_name AS issued_by_name \
         FROM invoices i JOIN users u ON u.id = i.issued_by WHERE i.id = $1",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

pub async fn id_for_sale(
    conn: &mut PgConnection,
    sale_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM invoices WHERE sale_id = $1")
        .bind(sale_id)
        .fetch_optional(conn)
        .await
}

pub async fn lines(
    conn: &mut PgConnection,
    invoice_id: Uuid,
) -> Result<Vec<InvoiceLine>, sqlx::Error> {
    sqlx::query_as::<_, InvoiceLine>(
        "SELECT line_no, product_name, packaging_name, quantity, unit_price, discount, line_total \
         FROM invoice_lines WHERE invoice_id = $1 ORDER BY line_no",
    )
    .bind(invoice_id)
    .fetch_all(conn)
    .await
}

pub struct InvoiceFilter {
    pub depot_id: Uuid,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    pub customer_id: Option<Uuid>,
    pub q: Option<String>,
    pub limit: i64,
    pub offset: i64,
}

pub async fn list(db: &PgPool, f: InvoiceFilter) -> Result<Vec<Invoice>, sqlx::Error> {
    sqlx::query_as::<_, Invoice>(
        "SELECT i.id, i.depot_id, i.number, i.sale_id, i.customer_id, i.issued_by, i.issued_at, \
                i.seller, i.buyer, i.sale_number, i.sale_date, i.price_type, i.subtotal, \
                i.discount_total, i.total, i.deposit_total, i.paid_total, i.change_due, \
                i.credit_total, i.payments, i.currency_code, i.currency_label, u.full_name AS issued_by_name \
         FROM invoices i JOIN users u ON u.id = i.issued_by \
         WHERE i.depot_id = $1 \
           AND ($2::timestamptz IS NULL OR i.issued_at >= $2) \
           AND ($3::timestamptz IS NULL OR i.issued_at < $3) \
           AND ($4::uuid IS NULL OR i.customer_id = $4) \
           AND ($5::text IS NULL OR strpos(lower(i.number), lower($5)) > 0 \
                OR strpos(lower(i.sale_number), lower($5)) > 0) \
         ORDER BY i.issued_at DESC, i.id DESC LIMIT $6 OFFSET $7",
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
