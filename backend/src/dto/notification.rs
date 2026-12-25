use serde::{Deserialize, Serialize};
use utoipa::IntoParams;

use crate::models::notification::NotificationRow;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct NotificationListParams {
    /// Uniquement les notifications non lues.
    #[serde(default)]
    pub unread_only: bool,
    /// Nombre de notifications (1 à 200, défaut 50).
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// Liste des notifications de l'utilisateur connecté, avec le nombre de non lues (tous les dépôts).
#[derive(Debug, Serialize)]
pub struct NotificationPage {
    pub unread_count: i64,
    pub items: Vec<NotificationRow>,
    pub limit: i64,
    pub offset: i64,
}

/// Résultat de « tout marquer comme lu ».
#[derive(Debug, Serialize)]
pub struct ReadAllResult {
    pub updated: u64,
}
