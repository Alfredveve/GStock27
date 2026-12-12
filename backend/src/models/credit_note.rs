use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

/// Avoir figé (retour sur vente facturée) : parties reprises de la facture.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct CreditNote {
    pub id: Uuid,
    pub depot_id: Uuid,
    pub number: String,
    pub invoice_id: Uuid,
    pub sale_return_id: Uuid,
    pub customer_id: Uuid,
    pub issued_by: Uuid,
    pub issued_at: DateTime<Utc>,
    pub seller: Value,
    pub buyer: Value,
    pub invoice_number: String,
    pub return_number: String,
    pub sale_number: String,
    pub reason: String,
    /// `cash` | `credit` | `other`.
    pub refund_method: String,
    pub total: Decimal,
    /// Devise figée à l'émission.
    pub currency_code: String,
    pub currency_label: String,
    pub issued_by_name: String,
    pub sale_id: Uuid,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct CreditNoteLine {
    pub line_no: i32,
    pub product_name: String,
    pub packaging_name: String,
    pub quantity: i64,
    pub unit_price: Decimal,
    pub amount: Decimal,
}

/// Référence courte (facture, retour).
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct CreditNoteRef {
    pub id: Uuid,
    pub number: String,
    pub issued_at: DateTime<Utc>,
    pub total: Decimal,
}
