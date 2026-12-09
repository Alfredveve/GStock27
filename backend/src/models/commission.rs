use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::Serialize;
use uuid::Uuid;

/// Taux de commission (% de la marge) d'un vendeur à partir de `effective_from`.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct CommissionRate {
    pub id: Uuid,
    pub user_id: Uuid,
    pub rate: Decimal,
    pub effective_from: NaiveDate,
    pub set_by: Uuid,
    pub set_by_name: String,
    pub created_at: DateTime<Utc>,
}

/// Événement de marge d'un vendeur : `sale` | `cancel` | `return`.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct MarginEvent {
    pub seller_id: Uuid,
    pub kind: String,
    pub at: DateTime<Utc>,
    pub sale_id: Uuid,
    pub sale_number: String,
    /// Numéro du retour pour `return`, sinon celui de la vente.
    pub document_number: String,
    pub margin: Decimal,
    /// Taux (%) à la date de la vente d'origine.
    pub rate: Decimal,
}

/// Versement de commission (immuable).
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct CommissionPayout {
    pub id: Uuid,
    pub depot_id: Uuid,
    pub seller_id: Uuid,
    pub period: NaiveDate,
    pub amount: Decimal,
    pub due_before: Decimal,
    pub user_id: Uuid,
    pub user_name: String,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
}
