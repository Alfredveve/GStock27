use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Inventory {
    pub id: Uuid,
    pub depot_id: Uuid,
    pub number: String,
    pub status: String,
    pub notes: Option<String>,
    pub opened_by: Uuid,
    pub opened_at: DateTime<Utc>,
    pub closed_by: Option<Uuid>,
    pub closed_at: Option<DateTime<Utc>>,
    pub close_reason: Option<String>,
    pub stock_operation_id: Option<Uuid>,
    /// Écart de valeur total, fixé à la validation.
    pub value_delta: Option<Decimal>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct InventoryLine {
    pub id: Uuid,
    pub inventory_id: Uuid,
    pub product_id: Uuid,
    pub packaging_id: Uuid,
    /// Stock théorique du conditionnement figé lors de la saisie.
    pub expected_quantity: i64,
    pub counted_quantity: i64,
    pub unit_cost: Option<Decimal>,
    pub value_delta: Option<Decimal>,
    pub counted_by: Uuid,
    pub updated_at: DateTime<Utc>,
}

impl InventoryLine {
    /// Écart en conditionnements (compté − théorique figé).
    pub fn difference(&self) -> i64 {
        self.counted_quantity - self.expected_quantity
    }
}
