//! Lectures de l'instantané de la caisse hors ligne (aucun coût ni solde client).
use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, sqlx::FromRow)]
pub struct ProductRow {
    pub id: Uuid,
    pub sku: String,
    pub name: String,
    pub track_stock: bool,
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
}

/// Lien générique (propriétaire → emballage, quantité) : composition ou emballages détenus.
#[derive(Debug, sqlx::FromRow)]
pub struct ContainerLink {
    pub owner_id: Uuid,
    pub container_id: Uuid,
    pub quantity: i64,
}

#[derive(Debug, sqlx::FromRow)]
pub struct ContainerRow {
    pub id: Uuid,
    pub name: String,
    pub deposit_price: Decimal,
}

#[derive(Debug, sqlx::FromRow)]
pub struct StockRow {
    pub product_id: Uuid,
    pub quantity_base: i64,
    pub min_quantity_base: Option<i64>,
}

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
}

pub async fn products(db: &PgPool) -> Result<Vec<ProductRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, sku, name, track_stock FROM products WHERE is_active ORDER BY lower(name), id",
    )
    .fetch_all(db)
    .await
}

pub async fn packagings(db: &PgPool) -> Result<Vec<PackagingRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT pk.id, pk.product_id, pk.name, pk.units_per_package, pk.is_base, pk.is_sellable, \
                pk.price_retail, pk.price_wholesale \
         FROM product_packagings pk JOIN products p ON p.id = pk.product_id \
         WHERE pk.is_active AND p.is_active \
         ORDER BY pk.product_id, pk.units_per_package, pk.id",
    )
    .fetch_all(db)
    .await
}

pub async fn compositions(db: &PgPool) -> Result<Vec<ContainerLink>, sqlx::Error> {
    sqlx::query_as(
        "SELECT pc.packaging_id AS owner_id, pc.container_id, pc.quantity::bigint AS quantity \
         FROM packaging_containers pc \
         JOIN product_packagings pk ON pk.id = pc.packaging_id AND pk.is_active \
         ORDER BY pc.packaging_id, pc.container_id",
    )
    .fetch_all(db)
    .await
}

pub async fn containers(db: &PgPool) -> Result<Vec<ContainerRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, name, deposit_price FROM containers WHERE is_active ORDER BY lower(name), id",
    )
    .fetch_all(db)
    .await
}

pub async fn stock(db: &PgPool, depot_id: Uuid) -> Result<Vec<StockRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT si.product_id, si.quantity_base, si.min_quantity_base FROM stock_items si \
         JOIN products p ON p.id = si.product_id AND p.is_active \
         WHERE si.depot_id = $1 ORDER BY si.product_id",
    )
    .bind(depot_id)
    .fetch_all(db)
    .await
}

pub async fn balances(db: &PgPool, depot_id: Uuid) -> Result<Vec<BalanceRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT sb.product_id, sb.packaging_id, sb.quantity FROM stock_balances sb \
         WHERE sb.depot_id = $1 AND sb.quantity <> 0 ORDER BY sb.product_id, sb.packaging_id",
    )
    .bind(depot_id)
    .fetch_all(db)
    .await
}

pub async fn customers(db: &PgPool) -> Result<Vec<CustomerRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, code, name, phone FROM customers WHERE is_active ORDER BY lower(name), id",
    )
    .fetch_all(db)
    .await
}

pub async fn customer_containers(db: &PgPool) -> Result<Vec<ContainerLink>, sqlx::Error> {
    sqlx::query_as(
        "SELECT cc.customer_id AS owner_id, cc.container_id, cc.quantity \
         FROM customer_containers cc JOIN customers c ON c.id = cc.customer_id AND c.is_active \
         WHERE cc.quantity > 0 ORDER BY cc.customer_id, cc.container_id",
    )
    .fetch_all(db)
    .await
}

pub async fn depot(db: &PgPool, depot_id: Uuid) -> Result<Option<(String, String)>, sqlx::Error> {
    sqlx::query_as("SELECT code, name FROM depots WHERE id = $1")
        .bind(depot_id)
        .fetch_optional(db)
        .await
}

pub async fn open_cash_session(
    db: &PgPool,
    user_id: Uuid,
    depot_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT id FROM cash_sessions WHERE user_id = $1 AND depot_id = $2 AND status = 'open'",
    )
    .bind(user_id)
    .bind(depot_id)
    .fetch_optional(db)
    .await
}
