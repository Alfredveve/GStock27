use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::IntoParams;
use utoipa::ToSchema;

use crate::{
    dto::common::money,
    models::inventory::{Inventory, InventoryLine},
};

#[derive(Debug, Default, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct OpenInventory {
    pub notes: Option<String>,
}

/// Saisie (ou ressaisie) de comptages : remplace le comptage du conditionnement.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CountRequest {
    pub lines: Vec<CountLine>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CountLine {
    pub packaging_id: uuid::Uuid,
    pub counted_quantity: i64,
    /// Coût d'UN conditionnement pour valoriser un surplus (sinon CUMP courant).
    #[serde(default, deserialize_with = "money::opt")]
    pub unit_cost: Option<Decimal>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CancelInventory {
    pub reason: String,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct InventoryListParams {
    pub status: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct InventoryLineView {
    #[serde(flatten)]
    pub line: InventoryLine,
    /// Écart en conditionnements (compté − théorique).
    pub difference: i64,
}

#[derive(Debug, Serialize)]
pub struct InventoryResponse {
    #[serde(flatten)]
    pub inventory: Inventory,
    pub lines: Vec<InventoryLineView>,
}
