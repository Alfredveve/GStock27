//! Synchronisation de la caisse hors ligne : envoi groupé des ventes (`sync/push`).
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    dto::{common::money, container::ContainerOpLine, sale::CreatePayment},
    models::sale::PriceType,
};

/// Lot de 1 à 50 opérations, traitées dans l'ordre, chacune dans sa propre transaction.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct SyncPush {
    pub operations: Vec<SyncOperation>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SyncKind {
    Sale,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct SyncOperation {
    /// Généré par l'appareil ; clé d'idempotence de la vente (même portée que `POST /sales`).
    pub operation_id: Uuid,
    pub kind: SyncKind,
    /// Heure de la vente sur l'appareil (informative).
    pub client_created_at: DateTime<Utc>,
    /// Référence du ticket provisoire (`HL-…`), 1 à 40 caractères `[A-Za-z0-9-]`.
    pub offline_ref: String,
    pub sale: OfflineSale,
}

/// Vente hors ligne : champs de `CreateSale` sans clé d'idempotence, avec le prix affiché.
#[derive(Debug, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct OfflineSale {
    #[serde(default = "default_price_type")]
    pub price_type: PriceType,
    #[serde(default)]
    pub customer_id: Option<Uuid>,
    /// Client de passage (hors ligne) : même règle que `POST /sales`.
    #[serde(default)]
    pub walk_in: Option<crate::dto::sale::WalkInCustomer>,
    pub lines: Vec<OfflineSaleLine>,
    pub payments: Vec<CreatePayment>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub containers_returned: Vec<ContainerOpLine>,
}

fn default_price_type() -> PriceType {
    PriceType::Retail
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct OfflineSaleLine {
    pub packaging_id: Uuid,
    pub quantity: i64,
    #[serde(default, deserialize_with = "money::opt")]
    pub discount: Option<Decimal>,
    /// Prix unitaire affiché sur l'appareil (actuel ou en vigueur dans les 36 dernières heures).
    #[serde(deserialize_with = "money::req")]
    pub unit_price: Decimal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SyncStatus {
    Applied,
    AppliedWithShortage,
    Rejected,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct Shortage {
    pub product_id: Uuid,
    pub packaging_id: Uuid,
    /// Unités de base vendues sans stock.
    pub missing_base: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SyncError {
    pub code: String,
    pub message: String,
    /// Vrai : la vente reste en file et sera renvoyée (ex. session de caisse fermée).
    pub retryable: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SyncResult {
    pub operation_id: Uuid,
    pub status: SyncStatus,
    pub sale_id: Option<Uuid>,
    pub number: Option<String>,
    pub shortages: Vec<Shortage>,
    /// Conditionnements vendus à un prix récent différent du prix actuel.
    pub price_mismatches: Vec<Uuid>,
    pub error: Option<SyncError>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SyncPushResponse {
    pub results: Vec<SyncResult>,
}

// ------------------------------- Instantané -------------------------------

/// Instantané du dépôt pour la caisse : catalogue, prix, emballages, stock connu, clients.
/// Aucun coût, CUMP, plafond ni solde client (conservé sur l'appareil).
#[derive(Debug, Serialize, ToSchema)]
pub struct SyncSnapshot {
    /// Heure serveur (hors empreinte ETag).
    pub generated_at: DateTime<Utc>,
    pub depot: SnapshotDepot,
    pub user: SnapshotUser,
    pub cash_session_id: Option<Uuid>,
    /// Devise de l'installation (ticket et billetage hors ligne).
    pub currency: crate::dto::settings::Currency,
    pub products: Vec<SnapshotProduct>,
    pub containers: Vec<SnapshotContainer>,
    pub stock: Vec<SnapshotStock>,
    pub customers: Vec<SnapshotCustomer>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SnapshotDepot {
    pub id: Uuid,
    pub code: String,
    pub name: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SnapshotUser {
    pub id: Uuid,
    pub role: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SnapshotProduct {
    pub id: Uuid,
    pub sku: String,
    pub name: String,
    pub track_stock: bool,
    pub packagings: Vec<SnapshotPackaging>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SnapshotPackaging {
    pub id: Uuid,
    pub name: String,
    pub units_per_package: i32,
    pub is_base: bool,
    pub is_sellable: bool,
    pub price_retail: Option<Decimal>,
    pub price_wholesale: Option<Decimal>,
    pub containers: Vec<SnapshotQty>,
}

/// Emballage et quantité (composition d'un conditionnement, emballages détenus).
#[derive(Debug, Serialize, ToSchema)]
pub struct SnapshotQty {
    pub container_id: Uuid,
    pub quantity: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SnapshotContainer {
    pub id: Uuid,
    pub name: String,
    pub deposit_price: Decimal,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SnapshotStock {
    pub product_id: Uuid,
    pub quantity_base: i64,
    /// Seuil de réserve (unité de base) : la caisse hors ligne ne vend pas sous ce niveau.
    pub min_quantity_base: Option<i64>,
    pub balances: Vec<SnapshotBalance>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SnapshotBalance {
    pub packaging_id: Uuid,
    pub quantity: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SnapshotCustomer {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub phone: Option<String>,
    pub containers: Vec<SnapshotQty>,
}
