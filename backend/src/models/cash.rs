use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CashMovementType {
    OpeningFloat,
    Sale,
    Refund,
    CashIn,
    CashOut,
    CustomerPayment,
    SupplierPayment,
    DepositRefund,
    CommissionPayout,
}

impl CashMovementType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::OpeningFloat => "opening_float",
            Self::Sale => "sale",
            Self::Refund => "refund",
            Self::CashIn => "cash_in",
            Self::CashOut => "cash_out",
            Self::CustomerPayment => "customer_payment",
            Self::SupplierPayment => "supplier_payment",
            Self::DepositRefund => "deposit_refund",
            Self::CommissionPayout => "commission_payout",
        }
    }
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct CashSession {
    pub id: Uuid,
    pub depot_id: Uuid,
    pub user_id: Uuid,
    pub status: String,
    pub opening_float: Decimal,
    pub opened_at: DateTime<Utc>,
    pub closed_at: Option<DateTime<Utc>>,
    pub closed_by: Option<Uuid>,
    pub expected_cash: Option<Decimal>,
    pub counted_cash: Option<Decimal>,
    pub difference: Option<Decimal>,
    pub closing_note: Option<String>,
    pub updated_at: DateTime<Utc>,
}

/// Total d'un type de mouvement sur une session (calcul SQL, exact sur toute la session).
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct CashTotal {
    pub movement_type: String,
    pub count: i64,
    pub total: Decimal,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct CashMovement {
    pub id: i64,
    pub session_id: Uuid,
    pub depot_id: Uuid,
    pub movement_type: String,
    pub amount: Decimal,
    pub reference_type: Option<String>,
    pub reference_id: Option<String>,
    pub user_id: Uuid,
    pub reason: Option<String>,
    pub created_at: DateTime<Utc>,
}
