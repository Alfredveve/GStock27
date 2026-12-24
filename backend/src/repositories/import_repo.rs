//! Reprise des données : en-têtes `data_imports` et recherches de rapprochement.

use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::repositories::catalog_repo::product_columns;
use crate::{
    dto::import::DataImportView,
    models::catalog::{Packaging, Product},
};

pub struct NewImport<'a> {
    pub id: Uuid,
    pub kind: &'a str,
    pub depot_id: Option<Uuid>,
    pub user_id: Uuid,
    pub file_hash: &'a str,
    pub row_count: i32,
    pub summary: &'a Value,
}

pub async fn insert(conn: &mut PgConnection, n: NewImport<'_>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO data_imports (id, kind, depot_id, user_id, file_hash, row_count, summary) \
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(n.id)
    .bind(n.kind)
    .bind(n.depot_id)
    .bind(n.user_id)
    .bind(n.file_hash)
    .bind(n.row_count)
    .bind(n.summary)
    .execute(conn)
    .await
    .map(|_| ())
}

pub async fn list(
    conn: &mut PgConnection,
    kind: Option<&str>,
    limit: i64,
    offset: i64,
) -> Result<Vec<DataImportView>, sqlx::Error> {
    sqlx::query_as::<_, DataImportView>(
        "SELECT i.id, i.kind, i.depot_id, d.code AS depot_code, i.user_id, \
                u.full_name AS user_name, i.file_hash, i.row_count, i.summary, i.created_at \
         FROM data_imports i \
         JOIN users u ON u.id = i.user_id \
         LEFT JOIN depots d ON d.id = i.depot_id \
         WHERE ($1::text IS NULL OR i.kind = $1) \
         ORDER BY i.created_at DESC, i.id \
         LIMIT $2 OFFSET $3",
    )
    .bind(kind)
    .bind(limit)
    .bind(offset)
    .fetch_all(conn)
    .await
}

// ----------------------------- Catalogue -----------------------------

pub async fn product_by_sku_for_update(
    conn: &mut PgConnection,
    sku: &str,
) -> Result<Option<Product>, sqlx::Error> {
    sqlx::query_as::<_, Product>(concat!(
        "SELECT ",
        product_columns!(),
        " FROM products WHERE lower(sku) = lower($1) FOR UPDATE"
    ))
    .bind(sku)
    .fetch_optional(conn)
    .await
}

pub async fn packagings_for_update(
    conn: &mut PgConnection,
    product_id: Uuid,
) -> Result<Vec<Packaging>, sqlx::Error> {
    sqlx::query_as::<_, Packaging>(
        "SELECT id, product_id, name, units_per_package, is_base, barcode, price_retail, \
                price_wholesale, purchase_price, is_sellable, is_purchasable, is_active, created_at, updated_at \
         FROM product_packagings WHERE product_id = $1 ORDER BY units_per_package, name \
         FOR UPDATE",
    )
    .bind(product_id)
    .fetch_all(conn)
    .await
}

pub async fn category_by_name(
    conn: &mut PgConnection,
    name: &str,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM categories WHERE lower(name) = lower($1)")
        .bind(name)
        .fetch_optional(conn)
        .await
}

/// Emballage actif désigné par son code ou son nom (insensible à la casse).
pub async fn container_by_key(
    conn: &mut PgConnection,
    key: &str,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT id FROM containers WHERE is_active AND (lower(code) = lower($1) OR lower(name) = lower($1)) \
         ORDER BY (lower(code) = lower($1)) DESC LIMIT 1",
    )
    .bind(key)
    .fetch_optional(conn)
    .await
}

/// Conditionnement portant déjà ce code-barres.
pub async fn barcode_owner(
    conn: &mut PgConnection,
    barcode: &str,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM product_packagings WHERE barcode = $1")
        .bind(barcode)
        .fetch_optional(conn)
        .await
}

// ----------------------------- Tiers -----------------------------

pub async fn customer_id_by_code(
    conn: &mut PgConnection,
    code: &str,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM customers WHERE lower(code) = lower($1)")
        .bind(code)
        .fetch_optional(conn)
        .await
}

pub async fn supplier_id_by_code(
    conn: &mut PgConnection,
    code: &str,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM suppliers WHERE lower(code) = lower($1)")
        .bind(code)
        .fetch_optional(conn)
        .await
}

pub async fn customer_has_entries(conn: &mut PgConnection, id: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM customer_ledger WHERE customer_id = $1)")
        .bind(id)
        .fetch_one(conn)
        .await
}

pub async fn supplier_has_entries(conn: &mut PgConnection, id: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM supplier_ledger WHERE supplier_id = $1)")
        .bind(id)
        .fetch_one(conn)
        .await
}

// ----------------------------- Stock -----------------------------

/// Conditionnement désigné par SKU + nom (insensibles à la casse) : (conditionnement, produit, type).
pub async fn packaging_by_sku(
    conn: &mut PgConnection,
    sku: &str,
    packaging: &str,
) -> Result<Option<(Uuid, Uuid, String)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT pk.id, p.id, p.kind FROM product_packagings pk JOIN products p ON p.id = pk.product_id \
         WHERE lower(p.sku) = lower($1) AND lower(pk.name) = lower($2)",
    )
    .bind(sku)
    .bind(packaging)
    .fetch_optional(conn)
    .await
}

pub async fn stock_has_movements(
    conn: &mut PgConnection,
    depot_id: Uuid,
    product_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM stock_movements WHERE depot_id = $1 AND product_id = $2)",
    )
    .bind(depot_id)
    .bind(product_id)
    .fetch_one(conn)
    .await
}

// ----------------------------- Emballages -----------------------------

/// Vides de cet emballage déjà mouvementés dans ce dépôt.
pub async fn depot_container_has_movements(
    conn: &mut PgConnection,
    depot_id: Uuid,
    container_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM container_movements \
                        WHERE depot_id = $1 AND container_id = $2 AND empty_delta <> 0)",
    )
    .bind(depot_id)
    .bind(container_id)
    .fetch_one(conn)
    .await
}

pub async fn customer_container_has_movements(
    conn: &mut PgConnection,
    customer_id: Uuid,
    container_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM container_movements \
                        WHERE customer_id = $1 AND container_id = $2 AND party_delta <> 0)",
    )
    .bind(customer_id)
    .bind(container_id)
    .fetch_one(conn)
    .await
}

pub async fn supplier_container_has_movements(
    conn: &mut PgConnection,
    supplier_id: Uuid,
    container_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM container_movements \
                        WHERE supplier_id = $1 AND container_id = $2 AND party_delta <> 0)",
    )
    .bind(supplier_id)
    .bind(container_id)
    .fetch_one(conn)
    .await
}
