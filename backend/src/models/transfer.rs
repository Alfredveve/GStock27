use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Transfer {
    pub id: Uuid,
    pub number: String,
    pub source_depot_id: Uuid,
    pub dest_depot_id: Uuid,
    pub status: String,
    /// Valeur exacte transférée (Σ lignes, au CUMP du dépôt source).
    pub total_value: Decimal,
    pub user_id: Uuid,
    pub stock_operation_id: Uuid,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub user_name: String,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct TransferLine {
    pub id: Uuid,
    pub transfer_id: Uuid,
    pub line_no: i32,
    pub product_id: Uuid,
    pub packaging_id: Uuid,
    pub quantity: i64,
    pub quantity_base: i64,
    pub value: Decimal,
    pub product_name: String,
    pub packaging_name: String,
}
