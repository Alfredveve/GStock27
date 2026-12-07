use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    dto::{
        common::Page,
        inventory::{
            CancelInventory, CountRequest, InventoryListParams, InventoryResponse, OpenInventory,
        },
    },
    errors::AppResult,
    extract::{AppJson, AppQuery},
    middleware::auth::AuthUser,
    models::inventory::Inventory,
    services::inventory_service as svc,
    state::AppState,
};

/// GET /api/v1/depots/{id}/inventories?status&limit&offset
pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<InventoryListParams>,
) -> AppResult<Json<Page<Inventory>>> {
    svc::list(&state, &auth, depot_id, p).await.map(Json)
}

/// POST /api/v1/depots/{id}/inventories — Admin/Superuser ; 409 si un inventaire est ouvert.
pub async fn open(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppJson(req): AppJson<OpenInventory>,
) -> AppResult<(StatusCode, Json<InventoryResponse>)> {
    let inv = svc::open(&state, &auth, depot_id, req).await?;
    Ok((StatusCode::CREATED, Json(inv)))
}

/// GET /api/v1/inventories/{id}
pub async fn get(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<InventoryResponse>> {
    svc::get(&state, &auth, id).await.map(Json)
}

/// PUT /api/v1/inventories/{id}/counts — saisie/ressaisie (tout utilisateur du dépôt).
pub async fn count(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<CountRequest>,
) -> AppResult<Json<InventoryResponse>> {
    svc::count(&state, &auth, id, req).await.map(Json)
}

/// POST /api/v1/inventories/{id}/validate — Admin/Superuser, audité.
pub async fn validate(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<InventoryResponse>> {
    svc::validate(&state, &auth, id).await.map(Json)
}

/// POST /api/v1/inventories/{id}/cancel — Admin/Superuser, audité.
pub async fn cancel(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<CancelInventory>,
) -> AppResult<Json<InventoryResponse>> {
    svc::cancel(&state, &auth, id, req).await.map(Json)
}
