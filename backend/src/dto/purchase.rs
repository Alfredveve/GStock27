use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::IntoParams;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    dto::{common::money, container::ContainerOpLine},
    models::{
        container::ContainerMovement,
        purchase::{PurchaseLine, PurchaseSummary, SupplierLedgerEntry},
        sale::PaymentMethod,
    },
};

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateSupplier {
    pub code: String,
    pub name: String,
    pub phone: Option<String>,
    pub address: Option<String>,
}

/// Mise à jour partielle ; `phone`/`address` : chaîne vide = effacer.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateSupplier {
    pub code: Option<String>,
    pub name: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct SupplierListParams {
    pub search: Option<String>,
    #[serde(default)]
    pub with_balance: bool,
    pub updated_since: Option<DateTime<Utc>>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// Paiement fournisseur (à l'achat ou ultérieur). `credit` interdit.
#[derive(Debug, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PaymentIn {
    pub method: PaymentMethod,
    #[serde(deserialize_with = "money::req")]
    pub amount: Decimal,
    pub reference: Option<String>,
}

/// Règlement fournisseur ultérieur (≤ solde dû). Idempotent.
#[derive(Debug, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct SupplierPayment {
    pub idempotency_key: String,
    pub depot_id: Uuid,
    pub method: PaymentMethod,
    #[serde(deserialize_with = "money::req")]
    pub amount: Decimal,
    pub reference: Option<String>,
}

/// Achat réceptionné : entrée en stock au coût saisi, dette fournisseur pour le reste à payer.
#[derive(Debug, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreatePurchase {
    pub idempotency_key: String,
    pub supplier_id: Uuid,
    pub supplier_reference: Option<String>,
    pub lines: Vec<CreatePurchaseLine>,
    #[serde(default)]
    pub payments: Vec<PaymentIn>,
    pub notes: Option<String>,
    /// Vides repris par le fournisseur à la livraison (emballage ou conditionnement).
    #[serde(default)]
    pub containers_returned: Vec<ContainerOpLine>,
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreatePurchaseLine {
    pub packaging_id: Uuid,
    pub quantity: i64,
    /// Coût d'achat d'un conditionnement.
    #[serde(deserialize_with = "money::req")]
    pub unit_cost: Decimal,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct PurchaseListParams {
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    pub supplier_id: Option<Uuid>,
    /// Numéro d'achat ou référence fournisseur (contient).
    pub q: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct PurchaseResponse {
    #[serde(flatten)]
    pub purchase: PurchaseSummary,
    pub lines: Vec<PurchaseLine>,
    /// Écritures fournisseur liées (achat + paiements).
    pub ledger: Vec<SupplierLedgerEntry>,
    /// Mouvements d'emballages (reçus pleins, vides repris).
    pub containers: Vec<ContainerMovement>,
}
