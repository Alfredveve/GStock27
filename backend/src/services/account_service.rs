//! Comptes en libre-service : inscription (en attente d'activation) et demandes de
//! réinitialisation de mot de passe, traitées par un Admin (aucun e-mail).

use serde_json::json;
use uuid::Uuid;

use crate::{
    dto::{
        common::{optional_text, required_text},
        user::{
            PasswordResetRequestCreate, PasswordResetRequestView, RegisterRequest, RegisterResponse,
        },
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::user::Role,
    repositories::{
        audit_repo::{self, AuditEntry},
        password_reset_repo, user_repo,
    },
    services::{
        password,
        user_service::{FULL_NAME_MAX, validate_username},
    },
    state::AppState,
};

/// Plafond de comptes en attente : borne l'abus de l'inscription publique.
pub const MAX_PENDING_ACCOUNTS: i64 = 50;
const RESET_MESSAGE_MAX: usize = 500;

fn entry<'a>(
    by: Option<Uuid>,
    action: &'a str,
    user_id: Uuid,
    new: Option<serde_json::Value>,
    reason: Option<&'a str>,
) -> AuditEntry<'a> {
    AuditEntry {
        user_id: by,
        depot_id: None,
        action,
        entity_type: "user",
        entity_id: Some(user_id.to_string()),
        old_values: None,
        new_values: new,
        reason,
        ip_address: None,
    }
}

/// Inscription : compte Vendeur inactif, sans dépôt, à activer par un Admin.
pub async fn register(state: &AppState, req: RegisterRequest) -> AppResult<RegisterResponse> {
    let username = validate_username(&req.username)?;
    let full_name = required_text("full_name", &req.full_name, FULL_NAME_MAX)?;
    password::validate_policy(&req.password)?;
    let hash = password::hash(req.password).await?;

    let mut tx = state.db.begin().await?;
    if user_repo::lock_and_count_pending(&mut tx).await? >= MAX_PENDING_ACCOUNTS {
        return Err(AppError::ServiceUnavailable(
            "trop d'inscriptions en attente : contactez votre administrateur".into(),
        ));
    }
    // Identifiant déjà pris → index unique → 409.
    let id = user_repo::insert_pending(&mut tx, &username, &full_name, &hash).await?;
    audit_repo::insert(
        &mut tx,
        entry(
            None,
            "user.register",
            id,
            Some(json!({ "username": username, "full_name": full_name, "role": "staff" })),
            None,
        ),
    )
    .await?;
    tx.commit().await?;
    Ok(RegisterResponse {
        username,
        pending_approval: true,
    })
}

/// Demande de réinitialisation. Réponse identique que le compte existe ou non
/// (pas d'énumération) ; seuls les comptes actifs ouvrent une demande, une à la fois.
pub async fn request_password_reset(
    state: &AppState,
    req: PasswordResetRequestCreate,
) -> AppResult<()> {
    let username = req.username.trim();
    let message = optional_text("message", req.message.as_deref(), RESET_MESSAGE_MAX)?;
    if username.is_empty() || username.chars().count() > 50 {
        return Ok(());
    }
    let Some(user) = user_repo::find_by_username(&state.db, username).await? else {
        return Ok(());
    };
    if !user.is_active {
        return Ok(());
    }
    let mut tx = state.db.begin().await?;
    if let Some(request_id) =
        password_reset_repo::insert_open(&mut tx, user.id, message.as_deref()).await?
    {
        audit_repo::insert(
            &mut tx,
            entry(
                None,
                "user.password_reset_request",
                user.id,
                Some(json!({ "request_id": request_id })),
                None,
            ),
        )
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

pub async fn list_reset_requests(
    state: &AppState,
    auth: &AuthUser,
) -> AppResult<Vec<PasswordResetRequestView>> {
    auth.require_role(&[Role::Admin])?;
    Ok(password_reset_repo::list_open(&state.db).await?)
}

/// Écarte une demande sans réinitialiser (demande non reconnue, déjà réglée de vive voix…).
pub async fn dismiss_reset_request(state: &AppState, auth: &AuthUser, id: Uuid) -> AppResult<()> {
    auth.require_role(&[Role::Admin])?;
    let mut tx = state.db.begin().await?;
    let user_id = password_reset_repo::close(&mut tx, id, "dismissed", auth.id())
        .await?
        .ok_or_else(|| AppError::NotFound("demande introuvable ou déjà traitée".into()))?;
    audit_repo::insert(
        &mut tx,
        entry(
            Some(auth.id()),
            "user.password_reset_dismiss",
            user_id,
            Some(json!({ "request_id": id })),
            None,
        ),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

/// Refus d'une inscription : le compte en attente (jamais connecté) est supprimé.
pub async fn reject_registration(state: &AppState, auth: &AuthUser, id: Uuid) -> AppResult<()> {
    auth.require_role(&[Role::Admin])?;
    let mut tx = state.db.begin().await?;
    let user = user_repo::find_for_update(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::NotFound("utilisateur introuvable".into()))?;
    if !user.pending_approval || user.last_login_at.is_some() {
        return Err(AppError::Conflict(
            "seule une inscription en attente peut être refusée : désactivez ce compte".into(),
        ));
    }
    user_repo::delete(&mut tx, id).await?;
    audit_repo::insert(
        &mut tx,
        AuditEntry {
            old_values: Some(json!({
                "username": user.username, "full_name": user.full_name,
                "created_at": user.created_at
            })),
            ..entry(Some(auth.id()), "user.reject", id, None, None)
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
