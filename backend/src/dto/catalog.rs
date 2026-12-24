use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::IntoParams;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    dto::common::{double_option, money},
    models::catalog::{Packaging, Product, ProductKind},
};

// ----------------------------- Catégories -----------------------------

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateCategory {
    pub name: String,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateCategory {
    pub name: Option<String>,
    pub is_active: Option<bool>,
}

// ----------------------------- Produits -----------------------------

#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct ProductListParams {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
    pub updated_since: Option<chrono::DateTime<chrono::Utc>>,
    /// Recherche : nom/SKU (contient) ou code-barres exact d'un conditionnement.
    pub search: Option<String>,
    pub category_id: Option<Uuid>,
    pub active: Option<bool>,
}

/// Unité de base (facteur 1) fournie à la création du produit.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct BaseUnitInput {
    pub name: String,
    pub barcode: Option<String>,
    #[serde(default, deserialize_with = "money::opt")]
    pub price_retail: Option<Decimal>,
    #[serde(default, deserialize_with = "money::opt")]
    pub price_wholesale: Option<Decimal>,
    /// Prix d'achat d'une unité. Optionnel.
    #[serde(default, deserialize_with = "money::opt")]
    pub purchase_price: Option<Decimal>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreatePackaging {
    pub name: String,
    pub units_per_package: i32,
    pub barcode: Option<String>,
    #[serde(default, deserialize_with = "money::opt")]
    pub price_retail: Option<Decimal>,
    #[serde(default, deserialize_with = "money::opt")]
    pub price_wholesale: Option<Decimal>,
    /// Prix d'achat du colis. Optionnel : par défaut, prix d'achat unitaire × unités.
    #[serde(default, deserialize_with = "money::opt")]
    pub purchase_price: Option<Decimal>,
    pub is_sellable: Option<bool>,
    pub is_purchasable: Option<bool>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateProduct {
    pub sku: String,
    pub name: String,
    pub category_id: Option<Uuid>,
    pub kind: Option<ProductKind>,
    pub is_alcoholic: Option<bool>,
    /// Par défaut : vrai pour un produit, faux (imposé) pour un service.
    pub track_stock: Option<bool>,
    pub base_unit: BaseUnitInput,
    #[serde(default)]
    pub packagings: Vec<CreatePackaging>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateProduct {
    pub sku: Option<String>,
    pub name: Option<String>,
    /// `null` = retirer la catégorie.
    #[serde(default, deserialize_with = "double_option")]
    pub category_id: Option<Option<Uuid>>,
    pub is_alcoholic: Option<bool>,
    pub track_stock: Option<bool>,
    pub is_active: Option<bool>,
    /// Seuil de marge du produit (%, Admin). Absent = inchangé, `null` = revenir au seuil global.
    #[serde(default, deserialize_with = "money::patch")]
    pub margin_threshold: Option<Option<Decimal>>,
}

/// `units_per_package` est immuable (le stock en dépend) : désactiver et recréer si besoin.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdatePackaging {
    pub name: Option<String>,
    #[serde(default, deserialize_with = "double_option")]
    pub barcode: Option<Option<String>>,
    #[serde(default, deserialize_with = "money::patch")]
    pub price_retail: Option<Option<Decimal>>,
    #[serde(default, deserialize_with = "money::patch")]
    pub price_wholesale: Option<Option<Decimal>>,
    #[serde(default, deserialize_with = "money::patch")]
    pub purchase_price: Option<Option<Decimal>>,
    /// Motif exigé (Admin) quand le nouveau prix est sous le seuil de marge ; audité.
    #[serde(default)]
    pub margin_reason: Option<String>,
    pub is_sellable: Option<bool>,
    pub is_purchasable: Option<bool>,
    pub is_active: Option<bool>,
}

#[derive(Serialize)]
pub struct ProductResponse {
    #[serde(flatten)]
    pub product: Product,
    /// Triés par facteur croissant (unité de base en premier).
    pub packagings: Vec<Packaging>,
}
