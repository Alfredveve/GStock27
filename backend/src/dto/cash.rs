use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::IntoParams;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    dto::common::money,
    models::cash::{CashSession, CashTotal},
};

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct OpenSession {
    #[serde(deserialize_with = "money::req")]
    pub opening_float: Decimal,
}

/// Apport (`cash_in`) ou retrait (`cash_out`) manuel : motif obligatoire, audité.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ManualMovement {
    pub kind: ManualKind,
    #[serde(deserialize_with = "money::req")]
    pub amount: Decimal,
    pub reason: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ManualKind {
    CashIn,
    CashOut,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CloseSession {
    #[serde(deserialize_with = "money::req")]
    pub counted_cash: Decimal,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct SessionListParams {
    pub user_id: Option<Uuid>,
    pub status: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct CashMovementParams {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct SessionResponse {
    #[serde(flatten)]
    pub session: CashSession,
    /// Espèces attendues en temps réel (= Σ mouvements).
    pub current_cash: Decimal,
    /// Totaux par type de mouvement (journal complet : `GET …/movements` pour le détail).
    pub totals: Vec<CashTotal>,
}
