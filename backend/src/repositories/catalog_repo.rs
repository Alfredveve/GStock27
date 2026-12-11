use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::models::catalog::{Category, Packaging, Product};

// ----------------------------- Catégories -----------------------------

pub async fn list_categories(
    db: &PgPool,
    updated_since: Option<DateTime<Utc>>,
    limit: i64,
    offset: i64,
) -> Result<Vec<Category>, sqlx::Error> {
    sqlx::query_as::<_, Category>(
        "SELECT id, name, is_active, created_at, updated_at FROM categories \
         WHERE ($1::timestamptz IS NULL OR updated_at > $1) \
         ORDER BY updated_at, id LIMIT $2 OFFSET $3",
    )
    .bind(updated_since)
    .bind(limit)
    .bind(offset)
    .fetch_all(db)
    .await
}

pub async fn insert_category(conn: &mut PgConnection, name: &str) -> Result<Category, sqlx::Error> {
    sqlx::query_as::<_, Category>(
        "INSERT INTO categories (name) VALUES ($1) \
         RETURNING id, name, is_active, created_at, updated_at",
    )
    .bind(name)
    .fetch_one(conn)
    .await
}

pub async fn find_category_for_update(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<Category>, sqlx::Error> {
    sqlx::query_as::<_, Category>(
        "SELECT id, name, is_active, created_at, updated_at FROM categories WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

pub async fn update_category(
    conn: &mut PgConnection,
    id: Uuid,
    name: &str,
    is_active: bool,
) -> Result<Category, sqlx::Error> {
    sqlx::query_as::<_, Category>(
        "UPDATE categories SET name = $2, is_active = $3 WHERE id = $1 \
         RETURNING id, name, is_active, created_at, updated_at",
    )
    .bind(id)
    .bind(name)
    .bind(is_active)
    .fetch_one(conn)
    .await
}

// ----------------------------- Produits -----------------------------

pub struct ProductFilter<'a> {
    pub updated_since: Option<DateTime<Utc>>,
    /// Motif LIKE déjà échappé (`%...%`).
    pub like: Option<&'a str>,
    /// Terme brut pour la recherche exacte par code-barres.
    pub barcode: Option<&'a str>,
    pub category_id: Option<Uuid>,
    pub active: Option<bool>,
    pub limit: i64,
    pub offset: i64,
}

pub async fn list_products(db: &PgPool, f: ProductFilter<'_>) -> Result<Vec<Product>, sqlx::Error> {
    sqlx::query_as::<_, Product>(
        "SELECT p.id, p.sku, p.name, p.category_id, p.kind, p.is_alcoholic, p.track_stock, \
                p.is_active, p.created_at, p.updated_at \
         FROM products p \
         WHERE ($1::timestamptz IS NULL OR p.updated_at > $1) \
           AND ($2::text IS NULL \
                OR lower(p.name) LIKE lower($2) ESCAPE '\\' \
                OR lower(p.sku) LIKE lower($2) ESCAPE '\\' \
                OR EXISTS (SELECT 1 FROM product_packagings pk \
                           WHERE pk.product_id = p.id AND pk.barcode = $3)) \
           AND ($4::uuid IS NULL OR p.category_id = $4) \
           AND ($5::boolean IS NULL OR p.is_active = $5) \
         ORDER BY p.updated_at, p.id LIMIT $6 OFFSET $7",
    )
    .bind(f.updated_since)
    .bind(f.like)
    .bind(f.barcode)
    .bind(f.category_id)
    .bind(f.active)
    .bind(f.limit)
    .bind(f.offset)
    .fetch_all(db)
    .await
}

pub async fn find_product(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<Product>, sqlx::Error> {
    sqlx::query_as::<_, Product>(
        "SELECT id, sku, name, category_id, kind, is_alcoholic, track_stock, is_active, \
                created_at, updated_at FROM products WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

pub async fn find_product_for_update(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<Product>, sqlx::Error> {
    sqlx::query_as::<_, Product>(
        "SELECT id, sku, name, category_id, kind, is_alcoholic, track_stock, is_active, \
                created_at, updated_at FROM products WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

pub struct NewProduct<'a> {
    pub sku: &'a str,
    pub name: &'a str,
    pub category_id: Option<Uuid>,
    pub kind: &'a str,
    pub is_alcoholic: bool,
    pub track_stock: bool,
}

pub async fn insert_product(
    conn: &mut PgConnection,
    p: NewProduct<'_>,
) -> Result<Product, sqlx::Error> {
    sqlx::query_as::<_, Product>(
        "INSERT INTO products (sku, name, category_id, kind, is_alcoholic, track_stock) \
         VALUES ($1, $2, $3, $4, $5, $6) \
         RETURNING id, sku, name, category_id, kind, is_alcoholic, track_stock, is_active, \
                   created_at, updated_at",
    )
    .bind(p.sku)
    .bind(p.name)
    .bind(p.category_id)
    .bind(p.kind)
    .bind(p.is_alcoholic)
    .bind(p.track_stock)
    .fetch_one(conn)
    .await
}

pub async fn update_product(conn: &mut PgConnection, p: &Product) -> Result<Product, sqlx::Error> {
    sqlx::query_as::<_, Product>(
        "UPDATE products SET sku = $2, name = $3, category_id = $4, is_alcoholic = $5, \
                track_stock = $6, is_active = $7 WHERE id = $1 \
         RETURNING id, sku, name, category_id, kind, is_alcoholic, track_stock, is_active, \
                   created_at, updated_at",
    )
    .bind(p.id)
    .bind(&p.sku)
    .bind(&p.name)
    .bind(p.category_id)
    .bind(p.is_alcoholic)
    .bind(p.track_stock)
    .bind(p.is_active)
    .fetch_one(conn)
    .await
}

/// Avance `updated_at` du produit quand un conditionnement change (synchro incrémentale).
pub async fn touch_product(conn: &mut PgConnection, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE products SET updated_at = now() WHERE id = $1")
        .bind(id)
        .execute(conn)
        .await
        .map(|_| ())
}

// ----------------------------- Conditionnements -----------------------------

pub async fn packagings_for(
    db: &PgPool,
    product_ids: &[Uuid],
) -> Result<Vec<Packaging>, sqlx::Error> {
    sqlx::query_as::<_, Packaging>(
        "SELECT id, product_id, name, units_per_package, is_base, barcode, price_retail, \
                price_wholesale, is_sellable, is_purchasable, is_active, created_at, updated_at \
         FROM product_packagings WHERE product_id = ANY($1) \
         ORDER BY product_id, units_per_package, name",
    )
    .bind(product_ids)
    .fetch_all(db)
    .await
}

pub async fn find_packaging_for_update(
    conn: &mut PgConnection,
    product_id: Uuid,
    id: Uuid,
) -> Result<Option<Packaging>, sqlx::Error> {
    sqlx::query_as::<_, Packaging>(
        "SELECT id, product_id, name, units_per_package, is_base, barcode, price_retail, \
                price_wholesale, is_sellable, is_purchasable, is_active, created_at, updated_at \
         FROM product_packagings WHERE id = $1 AND product_id = $2 FOR UPDATE",
    )
    .bind(id)
    .bind(product_id)
    .fetch_optional(conn)
    .await
}

pub struct NewPackaging<'a> {
    pub product_id: Uuid,
    pub name: &'a str,
    pub units_per_package: i32,
    pub is_base: bool,
    pub barcode: Option<&'a str>,
    pub price_retail: Option<Decimal>,
    pub price_wholesale: Option<Decimal>,
    pub is_sellable: bool,
    pub is_purchasable: bool,
}

pub async fn insert_packaging(
    conn: &mut PgConnection,
    p: NewPackaging<'_>,
) -> Result<Packaging, sqlx::Error> {
    sqlx::query_as::<_, Packaging>(
        "INSERT INTO product_packagings (product_id, name, units_per_package, is_base, barcode, \
                price_retail, price_wholesale, is_sellable, is_purchasable) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) \
         RETURNING id, product_id, name, units_per_package, is_base, barcode, price_retail, \
                   price_wholesale, is_sellable, is_purchasable, is_active, created_at, updated_at",
    )
    .bind(p.product_id)
    .bind(p.name)
    .bind(p.units_per_package)
    .bind(p.is_base)
    .bind(p.barcode)
    .bind(p.price_retail)
    .bind(p.price_wholesale)
    .bind(p.is_sellable)
    .bind(p.is_purchasable)
    .fetch_one(conn)
    .await
}

pub async fn update_packaging(
    conn: &mut PgConnection,
    p: &Packaging,
) -> Result<Packaging, sqlx::Error> {
    sqlx::query_as::<_, Packaging>(
        "UPDATE product_packagings SET name = $2, barcode = $3, price_retail = $4, \
                price_wholesale = $5, is_sellable = $6, is_purchasable = $7, is_active = $8 \
         WHERE id = $1 \
         RETURNING id, product_id, name, units_per_package, is_base, barcode, price_retail, \
                   price_wholesale, is_sellable, is_purchasable, is_active, created_at, updated_at",
    )
    .bind(p.id)
    .bind(&p.name)
    .bind(&p.barcode)
    .bind(p.price_retail)
    .bind(p.price_wholesale)
    .bind(p.is_sellable)
    .bind(p.is_purchasable)
    .bind(p.is_active)
    .fetch_one(conn)
    .await
}

/// Ce prix a-t-il été en vigueur pour ce conditionnement depuis `since` ? (historique des prix,
/// comparaison décimale exacte : `650` = `650.00`).
pub async fn price_seen_since(
    conn: &mut PgConnection,
    packaging_id: Uuid,
    price_type: crate::models::sale::PriceType,
    price: Decimal,
    since: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM packaging_price_history \
                         WHERE packaging_id = $1 AND price_type = $2 AND price = $3 \
                           AND (valid_to IS NULL OR valid_to >= $4))",
    )
    .bind(packaging_id)
    .bind(price_type.as_str())
    .bind(price)
    .bind(since)
    .fetch_one(conn)
    .await
}
