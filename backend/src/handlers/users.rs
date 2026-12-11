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
#[utoipa::path(
    get, path = "/users", tag = "users", params(ListParams),
    responses((status = 200, description = "Page d'utilisateurs"), (status = 403, description = "Admin uniquement"))
)]
pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    AppQuery(p): AppQuery<ListParams>,
) -> AppResult<Json<Page<UserResponse>>> {
    user_service::list(&state, &auth, p).await.map(Json)
}

/// GET /api/v1/users/{user_id} — Admin ou soi-même.
#[utoipa::path(
    get, path = "/users/{user_id}", tag = "users", params(("user_id" = Uuid, Path)),
    responses((status = 200, description = "Utilisateur"), (status = 404, description = "Introuvable"))
)]
pub async fn get(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<UserResponse>> {
    user_service::get(&state, &auth, id).await.map(Json)
}

/// POST /api/v1/users — Admin.
#[utoipa::path(
    post, path = "/users", tag = "users", request_body = CreateUser,
    responses((status = 201, description = "Utilisateur créé"), (status = 400, description = "Saisie invalide"), (status = 409, description = "Identifiant déjà pris"))
)]
pub async fn create(
    State(state): State<AppState>,
    auth: AuthUser,
    AppJson(req): AppJson<CreateUser>,
) -> AppResult<(StatusCode, Json<UserResponse>)> {
    let u = user_service::create(&state, &auth, req).await?;
    Ok((StatusCode::CREATED, Json(u)))
}

/// PATCH /api/v1/users/{user_id} — Admin.
#[utoipa::path(
    patch, path = "/users/{user_id}", tag = "users", params(("user_id" = Uuid, Path)), request_body = UpdateUser,
    responses((status = 200, description = "Utilisateur modifié"), (status = 404, description = "Introuvable"))
)]
pub async fn update(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<UpdateUser>,
) -> AppResult<Json<UserResponse>> {
    user_service::update(&state, &auth, id, req).await.map(Json)
}

/// PUT /api/v1/users/{user_id}/password — Admin (réinitialisation).
#[utoipa::path(
    put, path = "/users/{user_id}/password", tag = "users", params(("user_id" = Uuid, Path)), request_body = ResetPassword,
    responses((status = 204, description = "Mot de passe temporaire défini"), (status = 404, description = "Introuvable"))
)]
pub async fn reset_password(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<ResetPassword>,
) -> AppResult<StatusCode> {
    user_service::reset_password(&state, &auth, id, req).await?;
    Ok(StatusCode::NO_CONTENT)
}
