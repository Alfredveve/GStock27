use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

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
