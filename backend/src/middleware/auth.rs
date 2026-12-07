use axum::{extract::FromRequestParts, http::request::Parts};
use uuid::Uuid;

use crate::{
    errors::{AppError, AppResult},
    models::user::{Role, User},
    repositories::user_repo,
    state::AppState,
};

/// Utilisateur authentifié (extracteur axum).
/// Le JWT ne porte que l'identité : rôle et statut sont relus en base à chaque requête,
/// donc une désactivation ou un changement de rôle s'applique immédiatement.
pub struct AuthUser {
    pub user: User,
    pub role: Role,
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = parts
            .headers
            .get(axum::http::header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .ok_or(AppError::Unauthorized)?;

        let claims = state.jwt.verify(token)?;
        let user = user_repo::find_by_id(&state.db, claims.sub)
            .await?
            .filter(|u| u.is_active)
            .ok_or(AppError::Unauthorized)?;
        let role = user.role().map_err(AppError::Internal)?;
        Ok(Self { user, role })
    }
}

impl AuthUser {
    pub fn id(&self) -> Uuid {
        self.user.id
    }

    /// Exige l'un des rôles donnés (403 sinon).
    pub fn require_role(&self, allowed: &[Role]) -> AppResult<()> {
        if allowed.contains(&self.role) {
            Ok(())
        } else {
            Err(AppError::Forbidden)
        }
    }

    /// Contrôle d'accès par dépôt : Admin partout, sinon dépôt listé dans `user_depots`.
    pub async fn ensure_depot_access(&self, state: &AppState, depot_id: Uuid) -> AppResult<()> {
        if self.role == Role::Admin
            || user_repo::has_depot(&state.db, self.user.id, depot_id).await?
        {
            Ok(())
        } else {
            Err(AppError::Forbidden)
        }
    }
}
