use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    dto::{
        common::{ListParams, Page},
        depot::{CreateDepot, DepotResponse, UpdateDepot},
    },
    errors::AppResult,
    extract::{AppJson, AppQuery},
    middleware::auth::AuthUser,
    services::depot_service,
    state::AppState,
};

/// GET /api/v1/depots — Admin : tous ; autres : leurs dépôts.
pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    AppQuery(p): AppQuery<ListParams>,
) -> AppResult<Json<Page<DepotResponse>>> {
    depot_service::list(&state, &auth, p).await.map(Json)
}

/// GET /api/v1/depots/{id}
pub async fn get(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<DepotResponse>> {
    depot_service::get(&state, &auth, id).await.map(Json)
}

/// POST /api/v1/depots — Admin.
pub async fn create(
    State(state): State<AppState>,
    auth: AuthUser,
    AppJson(req): AppJson<CreateDepot>,
) -> AppResult<(StatusCode, Json<DepotResponse>)> {
    let d = depot_service::create(&state, &auth, req).await?;
    Ok((StatusCode::CREATED, Json(d)))
}

/// PATCH /api/v1/depots/{id} — Admin. `is_active: false` = désactivation (pas de suppression).
pub async fn update(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<UpdateDepot>,
) -> AppResult<Json<DepotResponse>> {
    depot_service::update(&state, &auth, id, req)
        .await
        .map(Json)
}
