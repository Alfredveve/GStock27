use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

/// Facture figée : `seller` / `buyer` = {code, name, address, phone} à l'émission,
/// `payments` = [{method, amount, reference}].
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Invoice {
    pub id: Uuid,
    pub depot_id: Uuid,
    pub number: String,
    pub sale_id: Uuid,
    pub customer_id: Uuid,
    pub issued_by: Uuid,
    pub issued_at: DateTime<Utc>,
    pub seller: Value,
    pub buyer: Value,
    pub sale_number: String,
    pub sale_date: DateTime<Utc>,
    pub price_type: String,
    pub subtotal: Decimal,
    pub discount_total: Decimal,
    pub total: Decimal,
    pub deposit_total: Decimal,
    pub paid_total: Decimal,
    pub change_due: Decimal,
    pub credit_total: Decimal,
    pub payments: Value,
    /// Devise figée à l'émission.
    pub currency_code: String,
    pub currency_label: String,
    pub issued_by_name: String,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct InvoiceLine {
    pub line_no: i32,
    pub product_name: String,
    pub packaging_name: String,
    pub quantity: i64,
    pub unit_price: Decimal,
    pub discount: Decimal,
    pub line_total: Decimal,
}
