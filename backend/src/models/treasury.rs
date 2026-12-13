use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Compte de trésorerie : coffre d'un dépôt (`safe`) ou compte bancaire (`bank`).
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct TreasuryAccount {
    pub id: Uuid,
    pub kind: String,
    pub depot_id: Option<Uuid>,
    pub depot_code: Option<String>,
    pub name: String,
    pub bank_name: Option<String>,
    pub account_number: Option<String>,
    pub balance: Decimal,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MovementType {
    SessionOpen,
    SessionClose,
    CashIn,
    CashOut,
    TransferOut,
    TransferIn,
    Expense,
    ExpenseReversal,
    BankIn,
    BankOut,
    Adjustment,
    /// Solde d'ouverture repris (compte sans mouvement).
    Opening,
}

impl MovementType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SessionOpen => "session_open",
            Self::SessionClose => "session_close",
            Self::CashIn => "cash_in",
            Self::CashOut => "cash_out",
            Self::TransferOut => "transfer_out",
            Self::TransferIn => "transfer_in",
            Self::Expense => "expense",
            Self::ExpenseReversal => "expense_reversal",
            Self::BankIn => "bank_in",
            Self::BankOut => "bank_out",
            Self::Adjustment => "adjustment",
            Self::Opening => "opening",
        }
    }
}

/// Ligne du registre avec le nom de l'opérateur.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct TreasuryMovement {
    pub id: i64,
    pub account_id: Uuid,
    pub movement_type: String,
    pub amount: Decimal,
    pub balance_after: Decimal,
    pub reference_type: Option<String>,
    pub reference_id: Option<String>,
    pub transfer_id: Option<Uuid>,
    pub user_id: Uuid,
    pub user_name: String,
    pub reason: Option<String>,
    pub created_at: DateTime<Utc>,
}
