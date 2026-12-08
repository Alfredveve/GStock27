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
pub async fn register(
    State(state): State<AppState>,
    AppJson(req): AppJson<RegisterRequest>,
) -> AppResult<(StatusCode, Json<RegisterResponse>)> {
    let r = account_service::register(&state, req).await?;
    Ok((StatusCode::CREATED, Json(r)))
}

/// POST /api/v1/auth/password-reset-requests — public, toujours 202 (pas d'énumération).
pub async fn request_password_reset(
    State(state): State<AppState>,
    AppJson(req): AppJson<PasswordResetRequestCreate>,
) -> AppResult<StatusCode> {
    account_service::request_password_reset(&state, req).await?;
    Ok(StatusCode::ACCEPTED)
}

/// GET /api/v1/password-reset-requests — Admin : demandes ouvertes.
pub async fn list_reset_requests(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<PasswordResetRequestView>>> {
    account_service::list_reset_requests(&state, &auth)
        .await
        .map(Json)
}

/// POST /api/v1/password-reset-requests/{id}/dismiss — Admin.
pub async fn dismiss_reset_request(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    account_service::dismiss_reset_request(&state, &auth, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// DELETE /api/v1/users/{id} — Admin : refus d'une inscription en attente uniquement.
pub async fn reject_registration(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    account_service::reject_registration(&state, &auth, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
