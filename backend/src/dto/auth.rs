use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::models::user::Role;

#[derive(Deserialize, ToSchema)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
    pub access_token: String,
    pub token_type: &'static str,
    pub expires_in: i64,
    pub user: MeResponse,
}

#[derive(Serialize)]
pub struct MeResponse {
    pub id: Uuid,
    pub username: String,
    pub full_name: String,
    pub role: Role,
    /// Dépôts autorisés. Vide pour un Admin (accès à tous les dépôts).
    pub depot_ids: Vec<Uuid>,
    /// Mot de passe temporaire : seul le changement de mot de passe est autorisé.
    pub must_change_password: bool,
}
