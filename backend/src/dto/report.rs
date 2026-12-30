use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use utoipa::IntoParams;
use utoipa::ToSchema;

use crate::models::report::{TodoCounts, TopProduct};

/// Période `[from, to[`. Défauts : tableau de bord = jour courant (fuseau `tz`) ;
/// rapports = 30 derniers jours. `tz` : nom IANA (défaut UTC).
#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct PeriodParams {
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    pub tz: Option<String>,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SalesGroupBy {
    Day,
    Product,
    Seller,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct SalesReportParams {
    pub group_by: SalesGroupBy,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    pub tz: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Period {
    pub from: DateTime<Utc>,
    pub to: DateTime<Utc>,
    pub tz: String,
}

#[derive(Debug, Serialize)]
pub struct SalesSummary {
    pub sales_count: i64,
    pub cancelled_count: i64,
    /// CA des ventes validées de la période, net de remises (hors consigne), avant retours.
    pub gross_revenue: Decimal,
    /// CA net : ventes − remboursements des retours de la période (à leur date).
    pub revenue: Decimal,
    /// Coût des ventes − coût des articles retournés remis en stock.
    pub cost: Decimal,
    pub margin: Decimal,
    pub returns_count: i64,
    /// Remboursements des retours de la période.
    pub returns_total: Decimal,
    /// Remboursements par mode (`cash`, `credit`, `other`).
    pub refunds: BTreeMap<String, Decimal>,
    pub discount_total: Decimal,
    pub deposit_total: Decimal,
    /// Encaissements par mode ; `cash` net de la monnaie rendue.
    pub payments: BTreeMap<String, Decimal>,
}

#[derive(Debug, Serialize)]
pub struct CountValue {
    pub count: i64,
    pub value: Decimal,
}

#[derive(Debug, Serialize)]
pub struct StockSummary {
    pub stock_value: Decimal,
    pub products_in_stock: i64,
    pub low_stock_count: i64,
    /// Produits en stock négatif (à régulariser), instantané hors période.
    pub to_regularize: i64,
}

#[derive(Debug, Serialize)]
pub struct ContainersSummary {
    /// Vides au dépôt (valeur de consigne).
    pub empties: CountValue,
    /// Emballages chez les clients, tous dépôts.
    pub held_by_customers: CountValue,
}

#[derive(Debug, Serialize)]
pub struct Dashboard {
    pub period: Period,
    pub sales: SalesSummary,
    pub purchases: CountValue,
    pub stock: StockSummary,
    /// Sessions de caisse ouvertes et espèces attendues.
    pub open_cash: CountValue,
    /// Créances clients (tous dépôts).
    pub receivables: CountValue,
    /// Dettes fournisseurs (tous dépôts).
    pub payables: CountValue,
    pub containers: ContainersSummary,
    pub top_products: Vec<TopProduct>,
    /// Actions en attente (« À traiter »), instantané hors période.
    pub todo: TodoCounts,
}

#[derive(Debug, Serialize)]
pub struct SalesReportRow {
    pub key: String,
    pub label: String,
    pub sales_count: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity_base: Option<i64>,
    /// Net des remboursements (`returns`).
    pub revenue: Decimal,
    pub cost: Decimal,
    pub margin: Decimal,
    pub returns: Decimal,
}

#[derive(Debug, Serialize)]
pub struct SalesReport {
    pub period: Period,
    pub rows: Vec<SalesReportRow>,
    pub totals: SalesReportTotals,
}

#[derive(Debug, Serialize)]
pub struct SalesReportTotals {
    pub revenue: Decimal,
    pub cost: Decimal,
    pub margin: Decimal,
    pub returns: Decimal,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ExportFormatParam {
    Xlsx,
    Pdf,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct SalesExportParams {
    pub format: ExportFormatParam,
    pub group_by: SalesGroupBy,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    pub tz: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct StockExportParams {
    pub format: ExportFormatParam,
    /// Uniquement les produits sous (ou au) seuil d'alerte.
    #[serde(default)]
    pub low_only: bool,
}
