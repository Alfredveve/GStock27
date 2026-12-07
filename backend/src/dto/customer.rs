use rust_decimal::Decimal;
use serde::Deserialize;
use uuid::Uuid;

use crate::{dto::common::money, models::sale::PaymentMethod};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateCustomer {
    pub code: String,
    pub name: String,
    pub phone: Option<String>,
    pub address: Option<String>,
    /// Admin/Superuser uniquement (sinon 403 si non nul).
    #[serde(default, deserialize_with = "money::opt")]
    pub credit_limit: Option<Decimal>,
}

/// Mise à jour partielle ; `phone`/`address` : chaîne vide = effacer.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateCustomer {
    pub code: Option<String>,
    pub name: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    #[serde(default, deserialize_with = "money::opt")]
    pub credit_limit: Option<Decimal>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CustomerListParams {
    /// Nom/code (contient) ou téléphone exact.
    pub search: Option<String>,
    /// Uniquement les clients avec un solde dû > 0.
    #[serde(default)]
    pub with_balance: bool,
    pub updated_since: Option<chrono::DateTime<chrono::Utc>>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// Règlement client (réduit la créance, plafonné au solde dû). Idempotent.
#[derive(Debug, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct CustomerPayment {
    pub idempotency_key: String,
    pub depot_id: Uuid,
    pub method: PaymentMethod,
    #[serde(deserialize_with = "money::req")]
    pub amount: Decimal,
    pub reference: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LedgerParams {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}
