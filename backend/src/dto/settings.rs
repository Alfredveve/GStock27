use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::dto::common::money;

/// Devise unique de l'installation (montants affichés, billetage, décimales des versements).
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct Currency {
    /// Code à 3 lettres (ex. `GNF`, `XOF`).
    pub code: String,
    /// Libellé affiché (ex. « GNF », « FCFA », « $ »).
    pub label: String,
    /// Décimales de la devise (0 à 4).
    pub decimals: i16,
    /// Coupures du billetage, décroissantes.
    #[schema(value_type = Vec<String>)]
    pub denominations: Vec<Decimal>,
}

/// Nouvelle devise (Admin). Aucun montant n'est converti.
#[derive(Debug, Deserialize, ToSchema)]
pub struct SetCurrency {
    pub code: String,
    pub label: String,
    pub decimals: i16,
    /// Montants en chaînes (`"0.25"`), décroissants.
    pub denominations: Vec<String>,
}

/// Seuil de marge minimale global, en pourcentage (0 à 100, 4 décimales au plus).
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct MarginSettings {
    #[schema(value_type = String)]
    pub min_margin_percent: Decimal,
}

/// Nouveau seuil global (Admin). Chaîne JSON obligatoire (`"20"`).
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct SetMarginSettings {
    #[serde(deserialize_with = "money::req")]
    #[schema(value_type = String)]
    pub min_margin_percent: Decimal,
}
