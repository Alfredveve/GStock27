use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct ExpenseCategory {
    pub id: Uuid,
    pub name: String,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Dépense avec noms joints (catégorie, compte, auteur, annulateur).
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct ExpenseView {
    pub id: Uuid,
    pub number: String,
    pub depot_id: Uuid,
    pub account_id: Uuid,
    pub account_name: String,
    pub category_id: Uuid,
    pub category_name: String,
    pub amount: Decimal,
    pub payee: String,
    pub reason: String,
    pub receipt_ref: Option<String>,
    pub user_id: Uuid,
    pub user_name: String,
    pub status: String,
    pub cancelled_at: Option<DateTime<Utc>>,
    pub cancelled_by: Option<Uuid>,
    pub cancelled_by_name: Option<String>,
    pub cancel_reason: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct CategoryTotal {
    pub category_id: Uuid,
    pub category_name: String,
    pub count: i64,
    pub total: Decimal,
}
