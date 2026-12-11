use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    dto::user::{
        PasswordResetRequestCreate, PasswordResetRequestView, RegisterRequest, RegisterResponse,
    },
    errors::AppResult,
    extract::AppJson,
    middleware::auth::AuthUser,
    services::account_service,
    state::AppState,
};

/// POST /api/v1/auth/register — public : compte créé en attente d'activation.
#[utoipa::path(
    post, path = "/auth/register", tag = "auth", security(()), request_body = RegisterRequest,
    responses((status = 201, description = "Compte créé en attente d'activation"), (status = 400, description = "Saisie invalide"), (status = 409, description = "Identifiant déjà pris"))
)]
pub async fn register(
    State(state): State<AppState>,
    AppJson(req): AppJson<RegisterRequest>,
) -> AppResult<(StatusCode, Json<RegisterResponse>)> {
    let r = account_service::register(&state, req).await?;
    Ok((StatusCode::CREATED, Json(r)))
}

/// POST /api/v1/auth/password-reset-requests — public, toujours 202 (pas d'énumération).
#[utoipa::path(
    post, path = "/auth/password-reset-requests", tag = "auth", security(()), request_body = PasswordResetRequestCreate,
    responses((status = 202, description = "Demande prise en compte"))
)]
pub async fn request_password_reset(
    State(state): State<AppState>,
    AppJson(req): AppJson<PasswordResetRequestCreate>,
) -> AppResult<StatusCode> {
    account_service::request_password_reset(&state, req).await?;
    Ok(StatusCode::ACCEPTED)
}

/// GET /api/v1/password-reset-requests — Admin : demandes ouvertes.
#[utoipa::path(
    get, path = "/password-reset-requests", tag = "users",
    responses((status = 200, description = "Demandes ouvertes"), (status = 403, description = "Admin uniquement"))
)]
pub async fn list_reset_requests(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<PasswordResetRequestView>>> {
    account_service::list_reset_requests(&state, &auth)
        .await
        .map(Json)
}

/// POST /api/v1/password-reset-requests/{reset_request_id}/dismiss — Admin.
#[utoipa::path(
    post, path = "/password-reset-requests/{reset_request_id}/dismiss", tag = "users", params(("reset_request_id" = Uuid, Path)),
    responses((status = 204, description = "Demande ignorée"), (status = 404, description = "Introuvable"))
)]
pub async fn dismiss_reset_request(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    account_service::dismiss_reset_request(&state, &auth, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// DELETE /api/v1/users/{user_id} — Admin : refus d'une inscription en attente uniquement.
#[utoipa::path(
    delete, path = "/users/{user_id}", tag = "users", params(("user_id" = Uuid, Path)),
    responses((status = 204, description = "Inscription refusée"), (status = 404, description = "Introuvable"), (status = 409, description = "Compte non en attente"))
)]
pub async fn reject_registration(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    account_service::reject_registration(&state, &auth, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
