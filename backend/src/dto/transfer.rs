use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::models::transfer::{Transfer, TransferLine};

/// Transfert immédiat du dépôt de l'URL (source) vers `dest_depot_id`. Idempotent.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CreateTransfer {
    pub idempotency_key: String,
    pub dest_depot_id: Uuid,
    pub lines: Vec<CreateTransferLine>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CreateTransferLine {
    pub packaging_id: Uuid,
    /// En conditionnements ; reçu dans le même conditionnement à destination.
    pub quantity: i64,
}

/// Direction relative au dépôt de l'URL.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TransferDirection {
    Outgoing,
    Incoming,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransferListParams {
    /// Absent : entrants et sortants.
    pub direction: Option<TransferDirection>,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct TransferResponse {
    #[serde(flatten)]
    pub transfer: Transfer,
    pub lines: Vec<TransferLine>,
}
