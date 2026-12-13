use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::IntoParams;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    dto::common::{double_option, money},
    models::treasury::TreasuryAccount,
};

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateBankAccount {
    pub name: String,
    pub bank_name: Option<String>,
    pub account_number: Option<String>,
}

/// Correctif minimal ; `null` vide les champs facultatifs.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateAccount {
    pub name: Option<String>,
    #[serde(default, deserialize_with = "double_option")]
    pub bank_name: Option<Option<String>>,
    #[serde(default, deserialize_with = "double_option")]
    pub account_number: Option<Option<String>>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum EntryKind {
    BankIn,
    BankOut,
    Adjustment,
    /// Solde d'ouverture repris (montant > 0, compte sans aucun mouvement, motif facultatif).
    Opening,
}

/// Opération manuelle : banque (montant > 0) ou ajustement (montant signé ≠ 0).
#[derive(Debug, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ManualEntry {
    pub idempotency_key: String,
    pub kind: EntryKind,
    /// Banque : > 0 ; ajustement : signé, ≠ 0.
    #[serde(deserialize_with = "money::req")]
    pub amount: Decimal,
    /// Obligatoire, sauf pour une reprise (`opening`).
    #[serde(default)]
    pub reason: String,
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateTransfer {
    pub idempotency_key: String,
    pub from_account_id: Uuid,
    pub to_account_id: Uuid,
    #[serde(deserialize_with = "money::req")]
    pub amount: Decimal,
    pub reference: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TransferResponse {
    pub transfer_id: Uuid,
    pub from: TreasuryAccount,
    pub to: TreasuryAccount,
}

#[derive(Debug, Default, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct MovementParams {
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    #[serde(rename = "type")]
    pub movement_type: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}
