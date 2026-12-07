use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::Serialize;
use uuid::Uuid;

/// En-tête de devis avec noms joints ; `expired` = ouvert et validité dépassée (date du serveur).
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Quote {
    pub id: Uuid,
    pub depot_id: Uuid,
    pub number: String,
    pub user_id: Uuid,
    pub customer_id: Option<Uuid>,
    /// `retail` | `wholesale`.
    pub price_type: String,
    /// `open` | `converted` | `cancelled`.
    pub status: String,
    pub valid_until: NaiveDate,
    pub subtotal: Decimal,
    pub discount_total: Decimal,
    pub total: Decimal,
    pub notes: Option<String>,
    pub sale_id: Option<Uuid>,
    pub closed_at: Option<DateTime<Utc>>,
    pub cancel_reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub expired: bool,
    pub user_name: String,
    pub customer_name: Option<String>,
    pub closed_by_name: Option<String>,
    pub sale_number: Option<String>,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct QuoteLine {
    pub id: Uuid,
    pub line_no: i32,
    pub product_id: Uuid,
    pub packaging_id: Uuid,
    pub quantity: i64,
    pub unit_price: Decimal,
    pub discount: Decimal,
    pub line_total: Decimal,
    pub product_name: String,
    pub packaging_name: String,
    pub units_per_package: i32,
}
