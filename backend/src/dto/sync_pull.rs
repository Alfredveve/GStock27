//! Réponse de `GET /sync/pull` : modifications depuis un curseur, pierres tombales comprises.
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::dto::sync::{SnapshotBalance, SnapshotQty};

/// Paramètres de `GET /sync/pull`.
#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct SyncPullParams {
    /// Curseur renvoyé par l'appel précédent ; absent = premier appel (tout l'historique).
    pub cursor: Option<String>,
    /// Lignes par entité et par page : 1 à 2000, défaut 500.
    pub limit: Option<i64>,
}

#[derive(Debug, Default, Serialize, ToSchema)]
pub struct SyncChanges {
    pub products: Vec<ProductChange>,
    pub packagings: Vec<PackagingChange>,
    pub containers: Vec<ContainerChange>,
    pub stock: Vec<StockChange>,
    pub customers: Vec<CustomerChange>,
    pub customer_holdings: Vec<HoldingChange>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SyncPullPage {
    pub generated_at: DateTime<Utc>,
    /// Vrai : rappeler l'endpoint avec `cursor` avant de considérer la synchro à jour.
    pub has_more: bool,
    /// Curseur opaque à renvoyer tel quel au prochain appel.
    pub cursor: String,
    pub changes: SyncChanges,
}

/// `is_active: false` = retiré : le client supprime l'élément de son cache.
#[derive(Debug, Serialize, ToSchema)]
pub struct ProductChange {
    pub id: Uuid,
    pub sku: String,
    pub name: String,
    pub track_stock: bool,
    pub is_active: bool,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PackagingChange {
    pub id: Uuid,
    pub product_id: Uuid,
    pub name: String,
    pub units_per_package: i32,
    pub is_base: bool,
    pub is_sellable: bool,
    pub price_retail: Option<Decimal>,
    pub price_wholesale: Option<Decimal>,
    pub containers: Vec<SnapshotQty>,
    pub is_active: bool,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ContainerChange {
    pub id: Uuid,
    pub name: String,
    pub deposit_price: Decimal,
    pub is_active: bool,
    pub updated_at: DateTime<Utc>,
}

/// État du stock d'un produit dans le dépôt (quantité de base et soldes par conditionnement).
#[derive(Debug, Serialize, ToSchema)]
pub struct StockChange {
    pub product_id: Uuid,
    pub quantity_base: i64,
    pub balances: Vec<SnapshotBalance>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CustomerChange {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub phone: Option<String>,
    pub is_active: bool,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HoldingChange {
    pub customer_id: Uuid,
    pub container_id: Uuid,
    pub quantity: i64,
    pub updated_at: DateTime<Utc>,
}
