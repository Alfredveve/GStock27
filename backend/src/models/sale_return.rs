use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::Serialize;
use uuid::Uuid;

/// En-tête de retour avec noms joints (opérateur, numéro de vente).
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct SaleReturn {
    pub id: Uuid,
    pub sale_id: Uuid,
    pub depot_id: Uuid,
    pub number: String,
    pub user_id: Uuid,
    pub reason: String,
    /// `cash` | `credit` | `other`.
    pub refund_method: String,
    pub refund_total: Decimal,
    /// Coût d'origine des articles retournés (remis en stock ou non).
    pub cost_total: Decimal,
    pub stock_operation_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub user_name: String,
    pub sale_number: String,
    /// Avoir émis (vente facturée), sinon `null`.
    pub credit_note_id: Option<Uuid>,
    pub credit_note_number: Option<String>,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct SaleReturnLine {
    pub id: Uuid,
    pub return_id: Uuid,
    pub sale_line_id: Uuid,
    pub line_no: i32,
    pub product_id: Uuid,
    pub packaging_id: Uuid,
    pub quantity: i64,
    pub quantity_base: i64,
    pub restocked: bool,
    pub refund_amount: Decimal,
    pub cost_amount: Decimal,
    pub product_name: String,
    pub packaging_name: String,
}
