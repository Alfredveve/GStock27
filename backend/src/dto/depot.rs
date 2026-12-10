use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::models::depot::{Depot, DepotKind};

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateDepot {
    pub code: String,
    pub name: String,
    #[serde(default)]
    pub kind: Option<DepotKind>,
    pub address: Option<String>,
    pub phone: Option<String>,
}

/// Mise à jour partielle. `address`/`phone` : chaîne vide = effacer.
#[derive(Debug, Default, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateDepot {
    pub code: Option<String>,
    pub name: Option<String>,
    pub kind: Option<DepotKind>,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct DepotResponse {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub kind: String,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Depot> for DepotResponse {
    fn from(d: Depot) -> Self {
        Self {
            id: d.id,
            code: d.code,
            name: d.name,
            kind: d.kind,
            address: d.address,
            phone: d.phone,
            is_active: d.is_active,
            created_at: d.created_at,
            updated_at: d.updated_at,
        }
    }
}
