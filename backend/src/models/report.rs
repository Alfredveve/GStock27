//! Agrégats en lecture seule (tableau de bord, rapports). Montants exacts (NUMERIC).
use rust_decimal::Decimal;
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct SalesTotals {
    pub sales_count: i64,
    pub cancelled_count: i64,
    pub revenue: Decimal,
    pub cost: Decimal,
    pub discount_total: Decimal,
    pub deposit_total: Decimal,
    pub change_total: Decimal,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct MethodTotal {
    pub method: String,
    pub amount: Decimal,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct CountAmount {
    pub count: i64,
    pub amount: Decimal,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct StockTotals {
    pub stock_value: Decimal,
    pub products_in_stock: i64,
    pub low_stock_count: i64,
    pub to_regularize: i64,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct TopProduct {
    pub product_id: Uuid,
    pub sku: String,
    pub name: String,
    /// Net des unités retournées.
    pub quantity_base: i64,
    /// CA net des remboursements.
    pub revenue: Decimal,
    /// Coût net des articles remis en stock.
    pub cost: Decimal,
    /// Remboursements de la période sur ce produit.
    pub returns: Decimal,
}

/// Retours de la période : nombre, remboursé, coût des articles remis en stock.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ReturnTotals {
    pub returns_count: i64,
    pub refund_total: Decimal,
    pub restocked_cost: Decimal,
}

/// Ligne de rapport brute (clé de regroupement + agrégats).
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ReportRow {
    pub key: String,
    pub label: String,
    pub sales_count: i64,
    pub quantity_base: Option<i64>,
    pub revenue: Decimal,
    pub cost: Decimal,
    /// Remboursements (retours de la période) inclus en négatif dans `revenue`.
    pub returns: Decimal,
}
