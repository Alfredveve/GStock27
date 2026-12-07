use axum::{Json, extract::State, http::StatusCode};

use crate::{
    dto::{
        auth::{LoginRequest, LoginResponse, MeResponse},
        user::ChangePassword,
    },
    errors::AppResult,
    extract::AppJson,
    middleware::auth::AuthUser,
    services::{auth_service, user_service},
    state::AppState,
};

/// POST /api/v1/auth/login
pub async fn login(
    State(state): State<AppState>,
    AppJson(req): AppJson<LoginRequest>,
) -> AppResult<Json<LoginResponse>> {
    auth_service::login(&state, req).await.map(Json)
}

/// POST /api/v1/auth/password — changer son propre mot de passe.
pub async fn change_password(
    State(state): State<AppState>,
    auth: AuthUser,
    AppJson(req): AppJson<ChangePassword>,
) -> AppResult<StatusCode> {
    user_service::change_password(&state, &auth, req).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// GET /api/v1/auth/me
pub async fn me(State(state): State<AppState>, auth: AuthUser) -> AppResult<Json<MeResponse>> {
    auth_service::me(&state.db, &auth.user).await.map(Json)
}
