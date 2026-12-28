use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::IntoParams;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{dto::common::money, models::stock::BalanceRow};

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct StockListParams {
    pub product_id: Option<Uuid>,
    /// Nom ou SKU (contient, casse ignorée).
    pub search: Option<String>,
    /// Uniquement les produits sous (ou au) seuil d'alerte.
    #[serde(default)]
    pub low_only: bool,
    /// Uniquement les produits en stock négatif (vendus hors ligne sans stock : à régulariser).
    #[serde(default)]
    pub negative_only: bool,
    /// Début de la période des quantités vendues (défaut : début du jour métier).
    pub from: Option<DateTime<Utc>>,
    /// Fin de la période des quantités vendues (défaut : maintenant).
    pub to: Option<DateTime<Utc>>,
    /// Tri : `name` (défaut), `updated_desc` (mise à jour la plus récente d'abord), `updated_asc`.
    pub sort: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct MovementListParams {
    pub product_id: Option<Uuid>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// Prévision de réapprovisionnement : horizon en jours (1 à 365, défaut 30), produit optionnel.
#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct ReplenishmentParams {
    pub product_id: Option<Uuid>,
    pub horizon_days: Option<i64>,
}

/// Prévision : sommes exactes uniquement. Moyenne journalière, jours avant rupture et quantité à
/// commander se calculent à l'affichage (`sold_base / window_days`), comme le tableau de bord.
#[derive(Debug, Serialize)]
pub struct ReplenishmentReport {
    /// Fenêtre d'historique des ventes, en jours.
    pub window_days: i64,
    pub horizon_days: i64,
    /// Produits vendus sur la fenêtre, triés : à commander d'abord, puis par nom.
    pub items: Vec<ReplenishmentView>,
}

#[derive(Debug, Serialize)]
pub struct ReplenishmentView {
    pub product_id: Uuid,
    pub sku: String,
    pub name: String,
    /// Stock courant, unité de base (peut être négatif : ventes hors ligne).
    pub current_base: i64,
    pub min_quantity_base: Option<i64>,
    /// Quantité vendue nette sur la fenêtre, unité de base.
    pub sold_base: i64,
    /// Vrai si le stock ne couvre pas l'horizon : `current × window < sold × horizon`.
    pub needs_reorder: bool,
    /// Conditionnements actifs du produit (base incluse), du plus grand au plus petit.
    pub packagings: Vec<ReplenishmentPackaging>,
}

#[derive(Debug, Serialize)]
pub struct ReplenishmentPackaging {
    pub name: String,
    pub units_per_package: i64,
    pub is_base: bool,
}

/// Activité récente de stock, tous dépôts accessibles (cloche de notifications).
#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct ActivityParams {
    /// Nombre de lignes de mouvement (1 à 200, défaut 100).
    pub limit: Option<i64>,
}

/// Ajustement de stock (casse, perte, stock initial, correction). Idempotent par `idempotency_key`.
#[derive(Debug, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AdjustmentRequest {
    pub idempotency_key: String,
    pub reason: String,
    pub lines: Vec<AdjustmentLine>,
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AdjustmentLine {
    pub packaging_id: Uuid,
    /// En conditionnements, signé : > 0 entrée, < 0 sortie (déconditionnement automatique).
    pub quantity: i64,
    /// Coût d'achat d'UN conditionnement (entrées uniquement) : alimente la valeur / le CUMP.
    #[serde(default, deserialize_with = "money::opt")]
    pub unit_cost: Option<Decimal>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ThresholdRequest {
    /// Seuil d'alerte en unité de base ; `null` = aucun seuil.
    pub min_quantity_base: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct BalanceView {
    pub packaging_id: Uuid,
    pub name: String,
    pub units_per_package: i32,
    pub quantity: i64,
}

impl From<BalanceRow> for BalanceView {
    fn from(b: BalanceRow) -> Self {
        Self {
            packaging_id: b.packaging_id,
            name: b.name,
            units_per_package: b.units_per_package,
            quantity: b.quantity,
        }
    }
}

/// Quantité vendue nette des retours sur la période, par conditionnement (en conditionnements).
#[derive(Debug, Serialize)]
pub struct SoldView {
    pub packaging_id: Uuid,
    pub name: String,
    pub units_per_package: i32,
    pub quantity: i64,
}

#[derive(Debug, Serialize)]
pub struct StockView {
    pub depot_id: Uuid,
    pub product_id: Uuid,
    pub sku: String,
    pub name: String,
    /// Total consolidé en unité de base.
    pub quantity_base: i64,
    /// Stock physique par conditionnement (non nuls, négatifs compris, du plus grand au plus petit).
    pub balances: Vec<BalanceView>,
    /// Ventes nettes des retours sur la période (liste seulement ; vide ailleurs).
    pub sold: Vec<SoldView>,
    pub stock_value: Decimal,
    /// CUMP par unité de base = stock_value / quantity_base (None si stock nul ou négatif).
    pub avg_cost: Option<Decimal>,
    pub min_quantity_base: Option<i64>,
    pub is_low: bool,
    /// Stock négatif (vente hors ligne sans stock) : à régulariser par le gérant.
    pub to_regularize: bool,
    pub updated_at: DateTime<Utc>,
}

/// Totaux de stock par produit, tous les dépôts accessibles.
#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct TotalsParams {
    /// Nom ou SKU (contient, casse ignorée).
    pub search: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// Total d'un produit : somme des dépôts accessibles, détail par dépôt.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ProductTotalView {
    pub product_id: Uuid,
    pub sku: String,
    pub name: String,
    /// Quantité en unité de base, somme de tous les dépôts listés.
    pub quantity_base: i64,
    /// Valeur de stock (somme des `stock_value`), exacte.
    pub stock_value: Decimal,
    pub depots: Vec<DepotTotalView>,
}

/// Valeur totale de stock d'un dépôt accessible (tous ses produits), avec alertes.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct DepotStockTotalView {
    pub depot_id: Uuid,
    pub depot_code: String,
    pub depot_name: String,
    /// Valeur de stock de tous les produits du dépôt, exacte.
    pub stock_value: Decimal,
    /// Produits à quantité positive.
    pub products_in_stock: i64,
    /// Produits sous leur seuil d'alerte.
    pub low_stock_count: i64,
    /// Produits à régulariser (stock négatif).
    pub to_regularize: i64,
}

/// Part d'un produit dans un dépôt.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct DepotTotalView {
    pub depot_id: Uuid,
    pub depot_code: String,
    pub depot_name: String,
    pub quantity_base: i64,
    pub stock_value: Decimal,
}
