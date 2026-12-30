//! Lectures keyset du pull `GET /sync/pull` : une requête SQL littérale par entité, triée par
//! `(updated_at, clé)`. Les lignes inactives sont renvoyées (pierres tombales) : aucun filtre
//! `is_active` ici.
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, sqlx::FromRow)]
pub struct ProductRow {
    pub id: Uuid,
    pub sku: String,
    pub name: String,
    pub track_stock: bool,
    pub is_active: bool,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct PackagingRow {
    pub id: Uuid,
    pub product_id: Uuid,
    pub name: String,
    pub units_per_package: i32,
    pub is_base: bool,
    pub is_sellable: bool,
    pub price_retail: Option<Decimal>,
    pub price_wholesale: Option<Decimal>,
    pub is_active: bool,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct ContainerRow {
    pub id: Uuid,
    pub name: String,
    pub deposit_price: Decimal,
    pub is_active: bool,
    pub updated_at: DateTime<Utc>,
}

/// Composition d'un emballage (`packaging_containers`, sans horodatage propre).
#[derive(Debug, sqlx::FromRow)]
pub struct CompositionRow {
    pub packaging_id: Uuid,
    pub container_id: Uuid,
    pub quantity: i64,
}

/// Stock d'un produit dans le dépôt (`stock_items`, clé `product_id`).
#[derive(Debug, sqlx::FromRow)]
pub struct StockRow {
    pub product_id: Uuid,
    pub quantity_base: i64,
    pub updated_at: DateTime<Utc>,
}

/// Solde par conditionnement, zéros compris (le client doit pouvoir remettre à zéro).
#[derive(Debug, sqlx::FromRow)]
pub struct BalanceRow {
    pub product_id: Uuid,
    pub packaging_id: Uuid,
    pub quantity: i64,
}

#[derive(Debug, sqlx::FromRow)]
pub struct CustomerRow {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub phone: Option<String>,
    pub is_active: bool,
    pub updated_at: DateTime<Utc>,
}

/// Emballages détenus par un client (`customer_containers`, zéros compris).
#[derive(Debug, sqlx::FromRow)]
pub struct HoldingRow {
    pub customer_id: Uuid,
    pub container_id: Uuid,
    pub quantity: i64,
    pub updated_at: DateTime<Utc>,
}

pub async fn products_after(
    db: &PgPool,
    at: DateTime<Utc>,
    key: Uuid,
    limit: i64,
) -> Result<Vec<ProductRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, sku, name, track_stock, is_active, updated_at FROM products \
         WHERE (updated_at, id) > ($1, $2) ORDER BY updated_at, id LIMIT $3",
    )
    .bind(at)
    .bind(key)
    .bind(limit)
    .fetch_all(db)
    .await
}

pub async fn packagings_after(
    db: &PgPool,
    at: DateTime<Utc>,
    key: Uuid,
    limit: i64,
) -> Result<Vec<PackagingRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, product_id, name, units_per_package, is_base, is_sellable, \
                price_retail, price_wholesale, is_active, updated_at \
         FROM product_packagings WHERE (updated_at, id) > ($1, $2) \
         ORDER BY updated_at, id LIMIT $3",
    )
    .bind(at)
    .bind(key)
    .bind(limit)
    .fetch_all(db)
    .await
}

pub async fn compositions_for(
    db: &PgPool,
    packaging_ids: &[Uuid],
) -> Result<Vec<CompositionRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT packaging_id, container_id, quantity::bigint AS quantity \
         FROM packaging_containers WHERE packaging_id = ANY($1) \
         ORDER BY packaging_id, container_id",
    )
    .bind(packaging_ids)
    .fetch_all(db)
    .await
}

pub async fn containers_after(
    db: &PgPool,
    at: DateTime<Utc>,
    key: Uuid,
    limit: i64,
) -> Result<Vec<ContainerRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, name, deposit_price, is_active, updated_at FROM containers \
         WHERE (updated_at, id) > ($1, $2) ORDER BY updated_at, id LIMIT $3",
    )
    .bind(at)
    .bind(key)
    .bind(limit)
    .fetch_all(db)
    .await
}

pub async fn stock_after(
    db: &PgPool,
    depot_id: Uuid,
    at: DateTime<Utc>,
    product_id: Uuid,
    limit: i64,
) -> Result<Vec<StockRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT product_id, quantity_base, updated_at FROM stock_items \
         WHERE depot_id = $1 AND (updated_at, product_id) > ($2, $3) \
         ORDER BY updated_at, product_id LIMIT $4",
    )
    .bind(depot_id)
    .bind(at)
    .bind(product_id)
    .bind(limit)
    .fetch_all(db)
    .await
}

pub async fn balances_for(
    db: &PgPool,
    depot_id: Uuid,
    product_ids: &[Uuid],
) -> Result<Vec<BalanceRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT product_id, packaging_id, quantity FROM stock_balances \
         WHERE depot_id = $1 AND product_id = ANY($2) ORDER BY product_id, packaging_id",
    )
    .bind(depot_id)
    .bind(product_ids)
    .fetch_all(db)
    .await
}

pub async fn customers_after(
    db: &PgPool,
    at: DateTime<Utc>,
    key: Uuid,
    limit: i64,
) -> Result<Vec<CustomerRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, code, name, phone, is_active, updated_at FROM customers \
         WHERE (updated_at, id) > ($1, $2) ORDER BY updated_at, id LIMIT $3",
    )
    .bind(at)
    .bind(key)
    .bind(limit)
    .fetch_all(db)
    .await
}

pub async fn holdings_after(
    db: &PgPool,
    at: DateTime<Utc>,
    customer_id: Uuid,
    container_id: Uuid,
    limit: i64,
) -> Result<Vec<HoldingRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT customer_id, container_id, quantity, updated_at FROM customer_containers \
         WHERE (updated_at, customer_id, container_id) > ($1, $2, $3) \
         ORDER BY updated_at, customer_id, container_id LIMIT $4",
    )
    .bind(at)
    .bind(customer_id)
    .bind(container_id)
    .bind(limit)
    .fetch_all(db)
    .await
}
