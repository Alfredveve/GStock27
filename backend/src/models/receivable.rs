use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::Serialize;
use uuid::Uuid;

/// Client en retard : dettes non soldées dont l'échéance est dépassée (FIFO).
#[derive(Debug, Clone, Serialize)]
pub struct OverdueCustomer {
    pub customer_id: Uuid,
    pub code: String,
    pub name: String,
    pub balance: Decimal,
    pub payment_term_days: i64,
    pub overdue_amount: Decimal,
    /// Date de la dette échue la plus ancienne (jour métier).
    pub oldest_overdue_date: NaiveDate,
}

/// Une ligne de grand livre d'un client suivi (jour métier) pour le calcul FIFO.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct LedgerDayRow {
    pub customer_id: Uuid,
    pub code: String,
    pub name: String,
    pub balance: Decimal,
    pub payment_term_days: i32,
    pub amount: Decimal,
    pub day: NaiveDate,
}
