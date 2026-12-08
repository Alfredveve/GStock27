use serde_json::json;
use sqlx::PgPool;

use crate::{
    config::BootstrapAdmin,
    dto::auth::{LoginRequest, LoginResponse, MeResponse},
    errors::{AppError, AppResult},
    models::user::{Role, User},
    repositories::{
        audit_repo::{self, AuditEntry},
        user_repo,
    },
    services::password,
    state::AppState,
};

pub async fn login(state: &AppState, req: LoginRequest) -> AppResult<LoginResponse> {
    let username = req.username.trim();
    if username.is_empty() || req.password.is_empty() {
        return Err(AppError::InvalidCredentials);
    }

    let user = user_repo::find_by_username(&state.db, username).await?;
    let valid =
        password::verify(req.password, user.as_ref().map(|u| u.password_hash.clone())).await?;

    // Même réponse pour : compte inconnu, mauvais mot de passe, compte désactivé.
    // Inscription en attente : signalée seulement si le mot de passe est correct.
    let user = match user {
        Some(u) if valid && u.is_active => u,
        Some(u) if valid && u.pending_approval => return Err(AppError::AccountPending),
        _ => {
            tracing::warn!(username, "échec de connexion");
            return Err(AppError::InvalidCredentials);
        }
    };

    user_repo::touch_last_login(&state.db, user.id).await?;
    let access_token = state.jwt.issue(user.id)?;
    Ok(LoginResponse {
        access_token,
        token_type: "Bearer",
        expires_in: state.jwt.ttl_seconds,
        user: me(&state.db, &user).await?,
    })
}

pub async fn me(db: &PgPool, user: &User) -> AppResult<MeResponse> {
    let role = user.role().map_err(AppError::Internal)?;
    Ok(MeResponse {
        id: user.id,
        username: user.username.clone(),
        full_name: user.full_name.clone(),
        role,
        // Admin : accès implicite à tous les dépôts (liste vide = non restreint).
        depot_ids: match role {
            Role::Admin => Vec::new(),
            _ => user_repo::depot_ids(db, user.id).await?,
        },
        must_change_password: user.must_change_password,
    })
}

/// Crée le premier Admin si aucun n'existe (idempotent, audité).
pub async fn bootstrap_admin(db: &PgPool, cfg: &BootstrapAdmin) -> AppResult<bool> {
    password::validate_policy(&cfg.password)?;
    let hash = password::hash(cfg.password.clone()).await?;

    let mut tx = db.begin().await?;
    // Sérialise les démarrages concurrents (plusieurs instances).
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext('gstock27.bootstrap_admin'))")
        .execute(&mut *tx)
        .await?;
    if user_repo::admin_exists(&mut tx).await? {
        return Ok(false);
    }
    let username = cfg.username.trim();
    let id = user_repo::insert(&mut tx, username, "Administrateur", &hash, Role::Admin).await?;
    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: None,
            depot_id: None,
            action: "user.bootstrap_admin",
            entity_type: "user",
            entity_id: Some(id.to_string()),
            old_values: None,
            new_values: Some(json!({ "username": username, "role": "admin" })),
            reason: Some("création du premier administrateur au démarrage"),
            ip_address: None,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(true)
}
