use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::models::accounting::AccountRole;

/// Compte du plan comptable. `used` : visé par une affectation ou une écriture figée.
#[derive(Debug, Clone, Serialize, ToSchema, sqlx::FromRow)]
pub struct AccountView {
    pub number: String,
    pub label: String,
    pub is_active: bool,
    pub used: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateAccount {
    /// 2 à 12 chiffres.
    pub number: String,
    pub label: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateAccount {
    pub label: Option<String>,
    pub is_active: Option<bool>,
}

/// Affectation effective d'un rôle (et de sa clé) à un compte.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct MappingView {
    pub role: AccountRole,
    pub key_id: Option<Uuid>,
    /// Code du dépôt, nom du compte de trésorerie ou de la catégorie.
    pub key_label: Option<String>,
    pub account_number: String,
    pub account_label: String,
    /// Vrai si aucune affectation explicite : compte par défaut.
    pub is_default: bool,
}

/// `account_number` absent ou `null` : retour au compte par défaut.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct SetMapping {
    pub role: AccountRole,
    pub key_id: Option<Uuid>,
    pub account_number: Option<String>,
}
