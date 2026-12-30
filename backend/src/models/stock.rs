use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MovementType {
    Adjustment,
    Unpack,
    Receipt,
    Sale,
    SaleCancel,
    SaleReturn,
    TransferOut,
    TransferIn,
    Inventory,
    /// Reprise du stock initial (solde d'ouverture valorisé).
    Opening,
}

impl MovementType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Adjustment => "adjustment",
            Self::Unpack => "unpack",
            Self::Receipt => "receipt",
            Self::Sale => "sale",
            Self::SaleCancel => "sale_cancel",
            Self::SaleReturn => "sale_return",
            Self::TransferOut => "transfer_out",
            Self::TransferIn => "transfer_in",
            Self::Inventory => "inventory",
            Self::Opening => "opening",
        }
    }
}

/// Ligne `stock_items` jointe au produit (vue de stock d'un dépôt).
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct StockItemRow {
    pub depot_id: Uuid,
    pub product_id: Uuid,
    pub sku: String,
    pub name: String,
    pub quantity_base: i64,
    pub stock_value: Decimal,
    pub min_quantity_base: Option<i64>,
    pub updated_at: DateTime<Utc>,
}

/// Solde physique d'un conditionnement (avec son facteur).
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct BalanceRow {
    pub product_id: Uuid,
    pub packaging_id: Uuid,
    pub name: String,
    pub units_per_package: i32,
    pub is_base: bool,
    pub quantity: i64,
}

/// Quantité vendue nette d'un conditionnement sur une période (ventes − retours).
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct SoldRow {
    pub product_id: Uuid,
    pub packaging_id: Uuid,
    pub name: String,
    pub units_per_package: i32,
    pub quantity: i64,
}

/// Produit vendu sur la fenêtre de prévision, avec son stock courant (unité de base).
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ReplenishmentRow {
    pub product_id: Uuid,
    pub sku: String,
    pub name: String,
    pub quantity_base: i64,
    pub min_quantity_base: Option<i64>,
    /// Quantité vendue nette sur la fenêtre, en unité de base (ventes − retours).
    pub sold_base: i64,
}

/// Mouvement avec son dépôt (activité multi-dépôts).
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct ActivityMovement {
    #[serde(flatten)]
    #[sqlx(flatten)]
    pub movement: Movement,
    pub depot_code: String,
    pub depot_name: String,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Movement {
    pub id: i64,
    pub operation_id: Uuid,
    pub depot_id: Uuid,
    pub product_id: Uuid,
    pub packaging_id: Uuid,
    pub movement_type: String,
    pub quantity: i64,
    pub quantity_base: i64,
    pub value_delta: Decimal,
    pub reference_type: Option<String>,
    pub reference_id: Option<String>,
    pub user_id: Option<Uuid>,
    pub reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub product_name: String,
    pub packaging_name: String,
    pub user_name: Option<String>,
}
