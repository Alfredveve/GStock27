use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::models::user::{Role, User};

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateUser {
    pub username: String,
    pub full_name: String,
    pub password: String,
    pub role: Role,
    #[serde(default)]
    pub depot_ids: Vec<Uuid>,
}

#[derive(Debug, Default, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateUser {
    pub full_name: Option<String>,
    pub role: Option<Role>,
    pub is_active: Option<bool>,
    /// Remplace entièrement la liste des dépôts autorisés.
    pub depot_ids: Option<Vec<Uuid>>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ResetPassword {
    pub new_password: String,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ChangePassword {
    pub current_password: String,
    pub new_password: String,
}

#[derive(Debug, Serialize)]
pub struct UserResponse {
    pub id: Uuid,
    pub username: String,
    pub full_name: String,
    pub role: String,
    pub is_active: bool,
    /// Inscription en libre-service non encore activée.
    pub pending_approval: bool,
    /// Mot de passe temporaire à changer à la prochaine connexion.
    pub must_change_password: bool,
    pub depot_ids: Vec<Uuid>,
    pub last_login_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl UserResponse {
    pub fn new(u: User, depot_ids: Vec<Uuid>) -> Self {
        Self {
            id: u.id,
            username: u.username,
            full_name: u.full_name,
            role: u.role,
            is_active: u.is_active,
            pending_approval: u.pending_approval,
            must_change_password: u.must_change_password,
            depot_ids,
            last_login_at: u.last_login_at,
            created_at: u.created_at,
            updated_at: u.updated_at,
        }
    }
}

/// Inscription en libre-service (POST /auth/register).
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct RegisterRequest {
    pub username: String,
    pub full_name: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct RegisterResponse {
    pub username: String,
    pub pending_approval: bool,
}

/// Demande de réinitialisation (POST /auth/password-reset-requests), sans authentification.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PasswordResetRequestCreate {
    pub username: String,
    #[serde(default)]
    pub message: Option<String>,
}

/// Demande ouverte, vue Admin.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct PasswordResetRequestView {
    pub id: Uuid,
    pub user_id: Uuid,
    pub username: String,
    pub full_name: String,
    pub message: Option<String>,
    pub created_at: DateTime<Utc>,
}
