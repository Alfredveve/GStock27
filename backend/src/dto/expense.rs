use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{dto::common::money, models::expense::CategoryTotal};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SaveCategory {
    pub name: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CreateExpense {
    pub idempotency_key: String,
    pub category_id: Uuid,
    #[serde(deserialize_with = "money::req")]
    pub amount: Decimal,
    pub payee: String,
    pub reason: String,
    pub receipt_ref: Option<String>,
    /// Défaut : coffre du dépôt ; sinon un compte bancaire actif.
    pub account_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CancelExpense {
    pub reason: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExpenseStatus {
    Active,
    Cancelled,
}

impl ExpenseStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Cancelled => "cancelled",
        }
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpenseListParams {
    pub category_id: Option<Uuid>,
    pub q: Option<String>,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    pub status: Option<ExpenseStatus>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SummaryParams {
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct ExpenseSummary {
    pub from: DateTime<Utc>,
    pub to: DateTime<Utc>,
    pub total: Decimal,
    pub categories: Vec<CategoryTotal>,
}
