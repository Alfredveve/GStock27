use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    dto::{
        common::{ListParams, Page},
        user::{CreateUser, ResetPassword, UpdateUser, UserResponse},
    },
    errors::AppResult,
    extract::{AppJson, AppQuery},
    middleware::auth::AuthUser,
    services::user_service,
    state::AppState,
};

/// GET /api/v1/users — Admin.
pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    AppQuery(p): AppQuery<ListParams>,
) -> AppResult<Json<Page<UserResponse>>> {
    user_service::list(&state, &auth, p).await.map(Json)
}

/// GET /api/v1/users/{id} — Admin ou soi-même.
pub async fn get(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<UserResponse>> {
    user_service::get(&state, &auth, id).await.map(Json)
}

/// POST /api/v1/users — Admin.
pub async fn create(
    State(state): State<AppState>,
    auth: AuthUser,
    AppJson(req): AppJson<CreateUser>,
) -> AppResult<(StatusCode, Json<UserResponse>)> {
    let u = user_service::create(&state, &auth, req).await?;
    Ok((StatusCode::CREATED, Json(u)))
}

/// PATCH /api/v1/users/{id} — Admin.
pub async fn update(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<UpdateUser>,
) -> AppResult<Json<UserResponse>> {
    user_service::update(&state, &auth, id, req).await.map(Json)
}

/// PUT /api/v1/users/{id}/password — Admin (réinitialisation).
pub async fn reset_password(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<ResetPassword>,
) -> AppResult<StatusCode> {
    user_service::reset_password(&state, &auth, id, req).await?;
    Ok(StatusCode::NO_CONTENT)
}
