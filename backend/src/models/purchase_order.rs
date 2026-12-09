use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::Serialize;
use uuid::Uuid;

/// Commande fournisseur + noms joints ; `remaining_lines` = lignes avec reliquat.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct PurchaseOrder {
    pub id: Uuid,
    pub depot_id: Uuid,
    pub number: String,
    pub supplier_id: Uuid,
    /// `open` | `partially_received` | `received` | `closed` | `cancelled`.
    pub status: String,
    pub expected_date: Option<NaiveDate>,
    /// Total estimatif (coûts prévus).
    pub total: Decimal,
    pub notes: Option<String>,
    pub user_id: Uuid,
    pub closed_at: Option<DateTime<Utc>>,
    pub close_reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub supplier_name: String,
    pub user_name: String,
    pub closed_by_name: Option<String>,
    pub remaining_lines: i64,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct PurchaseOrderLine {
    pub id: Uuid,
    pub line_no: i32,
    pub product_id: Uuid,
    pub packaging_id: Uuid,
    pub quantity: i64,
    pub received_quantity: i64,
    pub remaining_quantity: i64,
    /// Coût prévu d'un conditionnement.
    pub unit_cost: Decimal,
    pub line_total: Decimal,
    pub product_name: String,
    pub packaging_name: String,
    pub units_per_package: i32,
}

/// Réception (achat) liée à une commande.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct OrderReceipt {
    pub id: Uuid,
    pub number: String,
    pub supplier_reference: Option<String>,
    pub total: Decimal,
    pub user_name: String,
    pub created_at: DateTime<Utc>,
}
