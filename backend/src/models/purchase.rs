use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Supplier {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub phone: Option<String>,
    pub address: Option<String>,
    /// Montant dû au fournisseur (Σ grand livre) ; négatif = avance.
    pub balance: Decimal,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct SupplierLedgerEntry {
    pub id: i64,
    pub supplier_id: Uuid,
    pub depot_id: Uuid,
    pub entry_type: String,
    pub amount: Decimal,
    pub payment_method: Option<String>,
    pub reference_type: Option<String>,
    pub reference_id: Option<String>,
    pub user_id: Uuid,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub user_name: String,
    /// Numéro de l'achat lié (écritures `purchase`).
    pub purchase_number: Option<String>,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Purchase {
    pub id: Uuid,
    pub depot_id: Uuid,
    pub number: String,
    pub supplier_id: Uuid,
    pub supplier_reference: Option<String>,
    pub status: String,
    pub total: Decimal,
    pub paid_total: Decimal,
    pub user_id: Uuid,
    pub stock_operation_id: Uuid,
    pub notes: Option<String>,
    /// Commande fournisseur réceptionnée par cet achat.
    pub purchase_order_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct PurchaseLine {
    pub id: Uuid,
    pub purchase_id: Uuid,
    pub line_no: i32,
    pub product_id: Uuid,
    pub packaging_id: Uuid,
    pub quantity: i64,
    pub quantity_base: i64,
    pub unit_cost: Decimal,
    pub line_total: Decimal,
    pub purchase_order_line_id: Option<Uuid>,
    pub product_name: String,
    pub packaging_name: String,
}

/// Achat + noms joints (fournisseur, opérateur) pour l'affichage.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct PurchaseSummary {
    #[serde(flatten)]
    #[sqlx(flatten)]
    pub purchase: Purchase,
    pub supplier_name: String,
    pub user_name: String,
    pub purchase_order_number: Option<String>,
}
