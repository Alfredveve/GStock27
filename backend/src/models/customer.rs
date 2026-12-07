use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Customer {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub phone: Option<String>,
    pub address: Option<String>,
    /// Plafond d'encours ; 0 = pas de crédit.
    pub credit_limit: Decimal,
    /// Montant dû (Σ grand livre) ; négatif = avoir.
    pub balance: Decimal,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct LedgerEntry {
    pub id: i64,
    pub customer_id: Uuid,
    pub depot_id: Uuid,
    pub entry_type: String,
    pub amount: Decimal,
    pub payment_method: Option<String>,
    pub reference_type: Option<String>,
    pub reference_id: Option<String>,
    pub user_id: Uuid,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
    /// Opérateur (nom complet).
    pub user_name: String,
    /// Numéro de la vente liée (`reference_type = 'sale'`).
    pub sale_number: Option<String>,
}
