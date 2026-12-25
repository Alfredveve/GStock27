use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::IntoParams;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    dto::{common::money, container::ContainerOpLine},
    models::sale::{
        PaymentMethod, PriceType, Sale, SaleContainer, SaleLine, SaleNames, SalePayment,
    },
};

/// Vente POS comptant. Idempotente par `idempotency_key` (rejeu offline).
#[derive(Debug, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateSale {
    pub idempotency_key: String,
    #[serde(default = "default_price_type")]
    pub price_type: PriceType,
    /// Client (obligatoire pour un paiement `credit`).
    #[serde(default)]
    pub customer_id: Option<Uuid>,
    /// Client de passage, sans compte : téléphone obligatoire (fiche créée ou retrouvée par numéro).
    /// Exclusif de `customer_id` ; obligatoire si celui-ci est absent.
    #[serde(default)]
    pub walk_in: Option<WalkInCustomer>,
    pub lines: Vec<CreateSaleLine>,
    pub payments: Vec<CreatePayment>,
    pub notes: Option<String>,
    /// Vides rendus en échange (emballage ou conditionnement). Client identifié : déduits de son
    /// solde ; vente anonyme : déduits de la consigne facturée (≤ emballages vendus).
    #[serde(default)]
    pub containers_returned: Vec<ContainerOpLine>,
    /// Motif de dérogation à la vente à perte (Admin uniquement, audité `sale.loss_override`).
    #[serde(default)]
    pub loss_override_reason: Option<String>,
}

/// Identité d'un client de passage. Le téléphone identifie la fiche (chiffres uniquement).
#[derive(Debug, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct WalkInCustomer {
    pub phone: String,
    /// Nom facultatif, utilisé seulement à la création de la fiche.
    #[serde(default)]
    pub name: Option<String>,
}

fn default_price_type() -> PriceType {
    PriceType::Retail
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateSaleLine {
    pub packaging_id: Uuid,
    pub quantity: i64,
    /// Remise en montant sur la ligne (Admin/Superuser uniquement).
    #[serde(default, deserialize_with = "money::opt")]
    pub discount: Option<Decimal>,
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreatePayment {
    pub method: PaymentMethod,
    #[serde(deserialize_with = "money::req")]
    pub amount: Decimal,
    pub reference: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct SaleListParams {
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    pub seller_id: Option<Uuid>,
    pub status: Option<SaleStatusParam>,
    /// Recherche dans le numéro ou la référence hors ligne (sous-chaîne, casse ignorée).
    pub q: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SaleStatusParam {
    Completed,
    Cancelled,
}

impl SaleStatusParam {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Completed => "completed",
            Self::Cancelled => "cancelled",
        }
    }
}

#[derive(Debug, Serialize)]
pub struct SaleResponse {
    #[serde(flatten)]
    pub sale: Sale,
    #[serde(flatten)]
    pub names: SaleNames,
    pub lines: Vec<SaleLine>,
    pub payments: Vec<SalePayment>,
    pub containers: Vec<SaleContainer>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CancelSale {
    pub reason: String,
}
