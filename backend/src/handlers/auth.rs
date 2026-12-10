use axum::{Json, extract::State, http::StatusCode};

use crate::{
    dto::{
        auth::{LoginRequest, LoginResponse, MeResponse},
        user::ChangePassword,
    },
    errors::AppResult,
    extract::AppJson,
    middleware::auth::SessionUser,
    services::{auth_service, user_service},
    state::AppState,
};

/// POST /api/v1/auth/login
#[utoipa::path(
    post, path = "/auth/login", tag = "auth", security(()), request_body = LoginRequest,
    responses((status = 200, description = "Jeton JWT"), (status = 401, description = "Identifiants invalides"), (status = 403, description = "Compte inactif ou en attente"))
)]
pub async fn login(
    State(state): State<AppState>,
    AppJson(req): AppJson<LoginRequest>,
) -> AppResult<Json<LoginResponse>> {
    auth_service::login(&state, req).await.map(Json)
}

/// POST /api/v1/auth/password — changer son propre mot de passe (aussi le temporaire).
#[utoipa::path(
    post, path = "/auth/password", tag = "auth", request_body = ChangePassword,
    responses((status = 204, description = "Mot de passe changé"), (status = 400, description = "Mot de passe invalide"), (status = 401, description = "Non authentifié"))
)]
pub async fn change_password(
    State(state): State<AppState>,
    SessionUser(auth): SessionUser,
    AppJson(req): AppJson<ChangePassword>,
) -> AppResult<StatusCode> {
    user_service::change_password(&state, &auth, req).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// GET /api/v1/auth/me
#[utoipa::path(
    get, path = "/auth/me", tag = "auth",
    responses((status = 200, description = "Utilisateur courant"), (status = 401, description = "Non authentifié"))
)]
pub async fn me(
    State(state): State<AppState>,
    SessionUser(auth): SessionUser,
) -> AppResult<Json<MeResponse>> {
    auth_service::me(&state.db, &auth.user).await.map(Json)
}
