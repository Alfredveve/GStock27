use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::models::customer::{Customer, LedgerEntry};

pub struct CustomerFilter<'a> {
    pub like: Option<&'a str>,
    pub phone: Option<&'a str>,
    pub with_balance: bool,
    pub updated_since: Option<DateTime<Utc>>,
    pub limit: i64,
    pub offset: i64,
}

pub async fn list(db: &PgPool, f: CustomerFilter<'_>) -> Result<Vec<Customer>, sqlx::Error> {
    sqlx::query_as::<_, Customer>(
        "SELECT id, code, name, phone, address, credit_limit, balance, is_active, created_at, updated_at \
         FROM customers \
         WHERE ($1::text IS NULL OR lower(name) LIKE lower($1) ESCAPE '\\' \
                OR lower(code) LIKE lower($1) ESCAPE '\\' OR phone = $2) \
           AND (NOT $3 OR balance > 0) \
           AND ($4::timestamptz IS NULL OR updated_at > $4) \
         ORDER BY updated_at, id LIMIT $5 OFFSET $6",
    )
    .bind(f.like)
    .bind(f.phone)
    .bind(f.with_balance)
    .bind(f.updated_since)
    .bind(f.limit)
    .bind(f.offset)
    .fetch_all(db)
    .await
}

pub async fn find(conn: &mut PgConnection, id: Uuid) -> Result<Option<Customer>, sqlx::Error> {
    sqlx::query_as::<_, Customer>(
        "SELECT id, code, name, phone, address, credit_limit, balance, is_active, created_at, updated_at \
         FROM customers WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

/// Verrou client (`FOR UPDATE`) : contrôle d'encours et écritures sérialisés.
pub async fn lock(conn: &mut PgConnection, id: Uuid) -> Result<Option<Customer>, sqlx::Error> {
    sqlx::query_as::<_, Customer>(
        "SELECT id, code, name, phone, address, credit_limit, balance, is_active, created_at, updated_at \
         FROM customers WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

/// Verrou consultatif par numéro : sérialise la création des fiches de passage.
pub async fn lock_phone(conn: &mut PgConnection, digits: &str) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(format!("walk_in:{digits}"))
        .execute(conn)
        .await
        .map(|_| ())
}

/// Fiche la plus ancienne dont le téléphone contient ces chiffres : (id, actif).
pub async fn find_by_phone(
    conn: &mut PgConnection,
    digits: &str,
) -> Result<Option<(Uuid, bool)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, is_active FROM customers \
         WHERE regexp_replace(phone, '[^0-9]', '', 'g') = $1 \
         ORDER BY created_at LIMIT 1",
    )
    .bind(digits)
    .fetch_optional(conn)
    .await
}

pub struct NewCustomer<'a> {
    pub code: &'a str,
    pub name: &'a str,
    pub phone: Option<&'a str>,
    pub address: Option<&'a str>,
    pub credit_limit: Decimal,
}

pub async fn insert(conn: &mut PgConnection, c: NewCustomer<'_>) -> Result<Customer, sqlx::Error> {
    sqlx::query_as::<_, Customer>(
        "INSERT INTO customers (code, name, phone, address, credit_limit) VALUES ($1, $2, $3, $4, $5) \
         RETURNING id, code, name, phone, address, credit_limit, balance, is_active, created_at, updated_at",
    )
    .bind(c.code)
    .bind(c.name)
    .bind(c.phone)
    .bind(c.address)
    .bind(c.credit_limit)
    .fetch_one(conn)
    .await
}

/// Champs modifiables (le solde n'est modifié que par le grand livre).
pub async fn update(conn: &mut PgConnection, c: &Customer) -> Result<Customer, sqlx::Error> {
    sqlx::query_as::<_, Customer>(
        "UPDATE customers SET code = $2, name = $3, phone = $4, address = $5, credit_limit = $6, \
                is_active = $7 WHERE id = $1 \
         RETURNING id, code, name, phone, address, credit_limit, balance, is_active, created_at, updated_at",
    )
    .bind(c.id)
    .bind(&c.code)
    .bind(&c.name)
    .bind(&c.phone)
    .bind(&c.address)
    .bind(c.credit_limit)
    .bind(c.is_active)
    .fetch_one(conn)
    .await
}

pub struct NewEntry<'a> {
    pub customer_id: Uuid,
    pub depot_id: Uuid,
    pub entry_type: &'a str,
    pub amount: Decimal,
    pub payment_method: Option<&'a str>,
    pub reference_type: Option<&'a str>,
    pub reference_id: Option<&'a str>,
    pub user_id: Uuid,
    pub note: Option<&'a str>,
}

/// Écrit l'écriture et répercute le montant sur le solde (client verrouillé au préalable).
pub async fn post_entry(conn: &mut PgConnection, e: NewEntry<'_>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO customer_ledger (customer_id, depot_id, entry_type, amount, payment_method, \
                reference_type, reference_id, user_id, note) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(e.customer_id)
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
    sqlx::query("UPDATE customers SET balance = balance + $2 WHERE id = $1")
        .bind(e.customer_id)
        .bind(e.amount)
        .execute(conn)
        .await
        .map(|_| ())
}

pub async fn ledger(
    db: &PgPool,
    customer_id: Uuid,
    limit: i64,
    offset: i64,
) -> Result<Vec<LedgerEntry>, sqlx::Error> {
    sqlx::query_as::<_, LedgerEntry>(
        "SELECT l.id, l.customer_id, l.depot_id, l.entry_type, l.amount, l.payment_method, \
                l.reference_type, l.reference_id, l.user_id, l.note, l.created_at, \
                u.full_name AS user_name, s.number AS sale_number \
         FROM customer_ledger l \
         JOIN users u ON u.id = l.user_id \
         LEFT JOIN sales s ON l.reference_type = 'sale' AND s.id::text = l.reference_id \
         WHERE l.customer_id = $1 ORDER BY l.id DESC LIMIT $2 OFFSET $3",
    )
    .bind(customer_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(db)
    .await
}
