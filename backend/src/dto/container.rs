use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::IntoParams;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    dto::common::money,
    models::container::{ContainerBalance, ContainerMovement, ContainerMovementType},
};

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateContainer {
    pub code: String,
    pub name: String,
    #[serde(default, deserialize_with = "money::opt")]
    pub deposit_price: Option<Decimal>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateContainer {
    pub code: Option<String>,
    pub name: Option<String>,
    #[serde(default, deserialize_with = "money::opt")]
    pub deposit_price: Option<Decimal>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct ContainerListParams {
    #[serde(default)]
    pub include_inactive: bool,
}

/// Remplacement complet de la composition d'un conditionnement (liste vide = aucun emballage).
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct SetComposition {
    pub items: Vec<CompositionIn>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CompositionIn {
    pub container_id: Uuid,
    pub quantity: i32,
}

/// Opération d'emballages sur un dépôt. Idempotente.
#[derive(Debug, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ContainerOperation {
    pub idempotency_key: String,
    pub movement_type: ContainerMovementType,
    pub customer_id: Option<Uuid>,
    pub supplier_id: Option<Uuid>,
    pub reason: Option<String>,
    pub reference: Option<String>,
    pub lines: Vec<ContainerOpLine>,
}

/// Soit un emballage (`container_id`), soit un conditionnement (`packaging_id`) éclaté selon sa
/// composition (ex. 2 casiers de bière → 2 casiers + 48 bouteilles). Quantité signée uniquement
/// pour `adjustment`.
#[derive(Debug, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ContainerOpLine {
    pub container_id: Option<Uuid>,
    pub packaging_id: Option<Uuid>,
    pub quantity: i64,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct ContainerMovementParams {
    pub container_id: Option<Uuid>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct BalancesResponse {
    pub items: Vec<ContainerBalance>,
    /// Σ deposit_value.
    pub total_deposit_value: Decimal,
}

#[derive(Debug, Serialize)]
pub struct OperationResponse {
    pub operation_id: Uuid,
    pub movements: Vec<ContainerMovement>,
    /// `deposit_refund` : consigne remboursée en espèces (Σ quantité × prix de consigne).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refund_amount: Option<Decimal>,
}
