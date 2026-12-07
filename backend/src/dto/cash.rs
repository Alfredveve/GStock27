use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    dto::common::money,
    models::cash::{CashMovement, CashSession},
};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenSession {
    #[serde(deserialize_with = "money::req")]
    pub opening_float: Decimal,
}

/// Apport (`cash_in`) ou retrait (`cash_out`) manuel : motif obligatoire, audité.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManualMovement {
    pub kind: ManualKind,
    #[serde(deserialize_with = "money::req")]
    pub amount: Decimal,
    pub reason: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ManualKind {
    CashIn,
    CashOut,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CloseSession {
    #[serde(deserialize_with = "money::req")]
    pub counted_cash: Decimal,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionListParams {
    pub user_id: Option<Uuid>,
    pub status: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct SessionResponse {
    #[serde(flatten)]
    pub session: CashSession,
    /// Espèces attendues en temps réel (= Σ mouvements).
    pub current_cash: Decimal,
    pub movements: Vec<CashMovement>,
}
