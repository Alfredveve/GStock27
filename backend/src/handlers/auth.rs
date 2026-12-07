use axum::{Json, extract::State};

use crate::{
    dto::auth::{LoginRequest, LoginResponse, MeResponse},
    errors::AppResult,
    extract::AppJson,
    middleware::auth::AuthUser,
    services::auth_service,
    state::AppState,
};

/// POST /api/v1/auth/login
pub async fn login(
    State(state): State<AppState>,
    AppJson(req): AppJson<LoginRequest>,
) -> AppResult<Json<LoginResponse>> {
    auth_service::login(&state, req).await.map(Json)
}

/// GET /api/v1/auth/me
pub async fn me(State(state): State<AppState>, auth: AuthUser) -> AppResult<Json<MeResponse>> {
    auth_service::me(&state.db, &auth.user).await.map(Json)
}
