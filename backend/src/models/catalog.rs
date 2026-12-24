use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum ProductKind {
    Product,
    Service,
}

impl ProductKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Product => "product",
            Self::Service => "service",
        }
    }
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Category {
    pub id: Uuid,
    pub name: String,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Product {
    pub id: Uuid,
    pub sku: String,
    pub name: String,
    pub category_id: Option<Uuid>,
    pub kind: String,
    pub is_alcoholic: bool,
    pub track_stock: bool,
    pub is_active: bool,
    /// Seuil de marge propre au produit (%) ; `None` = seuil global.
    pub margin_threshold: Option<Decimal>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Conditionnement. Les prix (Decimal) sont sérialisés en chaîne JSON.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Packaging {
    pub id: Uuid,
    pub product_id: Uuid,
    pub name: String,
    pub units_per_package: i32,
    pub is_base: bool,
    pub barcode: Option<String>,
    pub price_retail: Option<Decimal>,
    pub price_wholesale: Option<Decimal>,
    /// Prix d'achat de référence (unité pour le détail, colis pour le gros). NULL = non saisi.
    pub purchase_price: Option<Decimal>,
    pub is_sellable: bool,
    pub is_purchasable: bool,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
