use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::models::purchase::{PurchaseLine, PurchaseSummary, Supplier, SupplierLedgerEntry};

// --------------------------------- Fournisseurs ---------------------------------

pub struct SupplierFilter<'a> {
    pub like: Option<&'a str>,
    pub with_balance: bool,
    pub updated_since: Option<DateTime<Utc>>,
    pub limit: i64,
    pub offset: i64,
}

pub async fn list_suppliers(
    db: &PgPool,
    f: SupplierFilter<'_>,
) -> Result<Vec<Supplier>, sqlx::Error> {
    sqlx::query_as::<_, Supplier>(
        "SELECT id, code, name, phone, address, balance, is_active, created_at, updated_at \
         FROM suppliers \
         WHERE ($1::text IS NULL OR lower(name) LIKE lower($1) ESCAPE '\\' \
                OR lower(code) LIKE lower($1) ESCAPE '\\') \
           AND (NOT $2 OR balance > 0) \
           AND ($3::timestamptz IS NULL OR updated_at > $3) \
         ORDER BY updated_at, id LIMIT $4 OFFSET $5",
    )
    .bind(f.like)
    .bind(f.with_balance)
    .bind(f.updated_since)
    .bind(f.limit)
    .bind(f.offset)
    .fetch_all(db)
    .await
}

pub async fn find_supplier(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<Supplier>, sqlx::Error> {
    sqlx::query_as::<_, Supplier>(
        "SELECT id, code, name, phone, address, balance, is_active, created_at, updated_at \
         FROM suppliers WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

/// Verrou fournisseur (`FOR UPDATE`) : écritures du grand livre sérialisées.
pub async fn lock_supplier(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<Supplier>, sqlx::Error> {
    sqlx::query_as::<_, Supplier>(
        "SELECT id, code, name, phone, address, balance, is_active, created_at, updated_at \
         FROM suppliers WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

pub async fn insert_supplier(
    conn: &mut PgConnection,
    code: &str,
    name: &str,
    phone: Option<&str>,
    address: Option<&str>,
) -> Result<Supplier, sqlx::Error> {
    sqlx::query_as::<_, Supplier>(
        "INSERT INTO suppliers (code, name, phone, address) VALUES ($1, $2, $3, $4) \
         RETURNING id, code, name, phone, address, balance, is_active, created_at, updated_at",
    )
    .bind(code)
    .bind(name)
    .bind(phone)
    .bind(address)
    .fetch_one(conn)
    .await
}

/// Champs modifiables (le solde n'est modifié que par le grand livre).
pub async fn update_supplier(
    conn: &mut PgConnection,
    s: &Supplier,
) -> Result<Supplier, sqlx::Error> {
    sqlx::query_as::<_, Supplier>(
        "UPDATE suppliers SET code = $2, name = $3, phone = $4, address = $5, is_active = $6 \
         WHERE id = $1 \
         RETURNING id, code, name, phone, address, balance, is_active, created_at, updated_at",
    )
    .bind(s.id)
    .bind(&s.code)
    .bind(&s.name)
    .bind(&s.phone)
    .bind(&s.address)
    .bind(s.is_active)
    .fetch_one(conn)
    .await
}

pub struct NewEntry<'a> {
    pub supplier_id: Uuid,
    pub depot_id: Uuid,
    pub entry_type: &'a str,
    pub amount: Decimal,
    pub payment_method: Option<&'a str>,
    pub reference_type: Option<&'a str>,
    pub reference_id: Option<&'a str>,
    pub user_id: Uuid,
    pub note: Option<&'a str>,
}

/// Écrit l'écriture et répercute le montant sur le solde (fournisseur verrouillé au préalable).
pub async fn post_entry(conn: &mut PgConnection, e: NewEntry<'_>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO supplier_ledger (supplier_id, depot_id, entry_type, amount, payment_method, \
                reference_type, reference_id, user_id, note) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(e.supplier_id)
    .bind(e.depot_id)
    .bind(e.entry_type)
    .bind(e.amount)
    .bind(e.payment_method)
    .bind(e.reference_type)
    .bind(e.reference_id)
    .bind(e.user_id)
    .bind(e.note)
    .execute(&mut *conn)
    .await?;
    sqlx::query("UPDATE suppliers SET balance = balance + $2 WHERE id = $1")
        .bind(e.supplier_id)
        .bind(e.amount)
        .execute(conn)
        .await
        .map(|_| ())
}

pub async fn ledger(
    db: &PgPool,
    supplier_id: Uuid,
    limit: i64,
    offset: i64,
) -> Result<Vec<SupplierLedgerEntry>, sqlx::Error> {
    sqlx::query_as::<_, SupplierLedgerEntry>(
        "SELECT l.id, l.supplier_id, l.depot_id, l.entry_type, l.amount, l.payment_method, \
                l.reference_type, l.reference_id, l.user_id, l.note, l.created_at, \
                u.full_name AS user_name, p.number AS purchase_number \
         FROM supplier_ledger l \
         JOIN users u ON u.id = l.user_id \
         LEFT JOIN purchases p ON l.reference_type = 'purchase' AND p.id::text = l.reference_id \
         WHERE l.supplier_id = $1 ORDER BY l.id DESC LIMIT $2 OFFSET $3",
    )
    .bind(supplier_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(db)
    .await
}

pub async fn ledger_for_purchase(
    conn: &mut PgConnection,
    purchase_id: Uuid,
) -> Result<Vec<SupplierLedgerEntry>, sqlx::Error> {
    sqlx::query_as::<_, SupplierLedgerEntry>(
        "SELECT l.id, l.supplier_id, l.depot_id, l.entry_type, l.amount, l.payment_method, \
                l.reference_type, l.reference_id, l.user_id, l.note, l.created_at, \
                u.full_name AS user_name, p.number AS purchase_number \
         FROM supplier_ledger l \
         JOIN users u ON u.id = l.user_id \
         LEFT JOIN purchases p ON l.reference_type = 'purchase' AND p.id::text = l.reference_id \
         WHERE l.reference_type = 'purchase' AND l.reference_id = $1 ORDER BY l.id",
    )
    .bind(purchase_id.to_string())
    .fetch_all(conn)
    .await
}

// ------------------------------------ Achats ------------------------------------

pub struct NewPurchase<'a> {
    pub depot_id: Uuid,
    pub number: &'a str,
    pub supplier_id: Uuid,
    pub supplier_reference: Option<&'a str>,
    pub total: Decimal,
    pub paid_total: Decimal,
    pub user_id: Uuid,
    pub stock_operation_id: Uuid,
    pub notes: Option<&'a str>,
    pub purchase_order_id: Option<Uuid>,
}

pub async fn insert_purchase(
    conn: &mut PgConnection,
    p: NewPurchase<'_>,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO purchases (depot_id, number, supplier_id, supplier_reference, total, paid_total, \
                user_id, stock_operation_id, notes, purchase_order_id) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) RETURNING id",
    )
    .bind(p.depot_id)
    .bind(p.number)
    .bind(p.supplier_id)
    .bind(p.supplier_reference)
    .bind(p.total)
    .bind(p.paid_total)
    .bind(p.user_id)
    .bind(p.stock_operation_id)
    .bind(p.notes)
    .bind(p.purchase_order_id)
    .fetch_one(conn)
    .await
}

pub struct NewLine {
    pub purchase_id: Uuid,
    pub line_no: i32,
    pub product_id: Uuid,
    pub packaging_id: Uuid,
    pub quantity: i64,
    pub quantity_base: i64,
    pub unit_cost: Decimal,
    pub line_total: Decimal,
    pub purchase_order_line_id: Option<Uuid>,
}

pub async fn insert_line(conn: &mut PgConnection, l: NewLine) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO purchase_lines (purchase_id, line_no, product_id, packaging_id, quantity, \
                quantity_base, unit_cost, line_total, purchase_order_line_id) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(l.purchase_id)
    .bind(l.line_no)
    .bind(l.product_id)
    .bind(l.packaging_id)
    .bind(l.quantity)
    .bind(l.quantity_base)
    .bind(l.unit_cost)
    .bind(l.line_total)
    .bind(l.purchase_order_line_id)
    .execute(conn)
    .await
    .map(|_| ())
}

pub async fn find_purchase(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<PurchaseSummary>, sqlx::Error> {
    sqlx::query_as::<_, PurchaseSummary>(
        "SELECT p.id, p.depot_id, p.number, p.supplier_id, p.supplier_reference, p.status, p.total, \
                p.paid_total, p.user_id, p.stock_operation_id, p.notes, p.purchase_order_id, p.created_at, \
                p.updated_at, s.name AS supplier_name, u.full_name AS user_name, \
                o.number AS purchase_order_number \
         FROM purchases p JOIN suppliers s ON s.id = p.supplier_id JOIN users u ON u.id = p.user_id \
         LEFT JOIN purchase_orders o ON o.id = p.purchase_order_id \
         WHERE p.id = $1",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

pub async fn lines(
    conn: &mut PgConnection,
    purchase_id: Uuid,
) -> Result<Vec<PurchaseLine>, sqlx::Error> {
    sqlx::query_as::<_, PurchaseLine>(
        "SELECT l.id, l.purchase_id, l.line_no, l.product_id, l.packaging_id, l.quantity, \
                l.quantity_base, l.unit_cost, l.line_total, l.purchase_order_line_id, \
                p.name AS product_name, \
                k.name AS packaging_name \
         FROM purchase_lines l JOIN products p ON p.id = l.product_id \
         JOIN product_packagings k ON k.id = l.packaging_id \
         WHERE l.purchase_id = $1 ORDER BY l.line_no",
    )
    .bind(purchase_id)
    .fetch_all(conn)
    .await
}

pub struct PurchaseFilter {
    pub depot_id: Uuid,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    pub supplier_id: Option<Uuid>,
    pub like: Option<String>,
    pub limit: i64,
    pub offset: i64,
}

pub async fn list_purchases(
    db: &PgPool,
    f: PurchaseFilter,
) -> Result<Vec<PurchaseSummary>, sqlx::Error> {
    sqlx::query_as::<_, PurchaseSummary>(
        "SELECT p.id, p.depot_id, p.number, p.supplier_id, p.supplier_reference, p.status, p.total, \
                p.paid_total, p.user_id, p.stock_operation_id, p.notes, p.purchase_order_id, p.created_at, \
                p.updated_at, s.name AS supplier_name, u.full_name AS user_name, \
                o.number AS purchase_order_number \
         FROM purchases p JOIN suppliers s ON s.id = p.supplier_id JOIN users u ON u.id = p.user_id \
         LEFT JOIN purchase_orders o ON o.id = p.purchase_order_id \
         WHERE p.depot_id = $1 \
           AND ($2::timestamptz IS NULL OR p.created_at >= $2) \
           AND ($3::timestamptz IS NULL OR p.created_at < $3) \
           AND ($4::uuid IS NULL OR p.supplier_id = $4) \
           AND ($7::text IS NULL OR p.number ILIKE $7 ESCAPE '\\' \
                OR p.supplier_reference ILIKE $7 ESCAPE '\\') \
         ORDER BY p.created_at DESC, p.id DESC LIMIT $5 OFFSET $6",
    )
    .bind(f.depot_id)
    .bind(f.from)
    .bind(f.to)
    .bind(f.supplier_id)
    .bind(f.limit)
    .bind(f.offset)
    .bind(f.like)
    .fetch_all(db)
    .await
}
