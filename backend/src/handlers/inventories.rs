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

/// GET /api/v1/depots/{depot_id}/inventories?status&limit&offset
#[utoipa::path(
    get, path = "/depots/{depot_id}/inventories", tag = "stock", params(("depot_id" = Uuid, Path), InventoryListParams),
    responses((status = 200, description = "Inventaires"))
)]
pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<InventoryListParams>,
) -> AppResult<Json<Page<Inventory>>> {
    svc::list(&state, &auth, depot_id, p).await.map(Json)
}

/// POST /api/v1/depots/{depot_id}/inventories — Admin/Superuser ; 409 si un inventaire est ouvert.
#[utoipa::path(
    post, path = "/depots/{depot_id}/inventories", tag = "stock", params(("depot_id" = Uuid, Path)), request_body = OpenInventory,
    responses((status = 201, description = "Inventaire ouvert"), (status = 409, description = "Inventaire déjà ouvert"))
)]
pub async fn open(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppJson(req): AppJson<OpenInventory>,
) -> AppResult<(StatusCode, Json<InventoryResponse>)> {
    let inv = svc::open(&state, &auth, depot_id, req).await?;
    Ok((StatusCode::CREATED, Json(inv)))
}

/// GET /api/v1/inventories/{inventory_id}
#[utoipa::path(
    get, path = "/inventories/{inventory_id}", tag = "stock", params(("inventory_id" = Uuid, Path)),
    responses((status = 200, description = "Inventaire"), (status = 404, description = "Introuvable"))
)]
pub async fn get(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<InventoryResponse>> {
    svc::get(&state, &auth, id).await.map(Json)
}

/// PUT /api/v1/inventories/{inventory_id}/counts — saisie/ressaisie (tout utilisateur du dépôt).
#[utoipa::path(
    put, path = "/inventories/{inventory_id}/counts", tag = "stock", params(("inventory_id" = Uuid, Path)), request_body = CountRequest,
    responses((status = 200, description = "Comptages enregistrés"), (status = 409, description = "Inventaire clos"))
)]
pub async fn count(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<CountRequest>,
) -> AppResult<Json<InventoryResponse>> {
    svc::count(&state, &auth, id, req).await.map(Json)
}

/// POST /api/v1/inventories/{inventory_id}/validate — Admin/Superuser, audité.
#[utoipa::path(
    post, path = "/inventories/{inventory_id}/validate", tag = "stock", params(("inventory_id" = Uuid, Path)),
    responses((status = 200, description = "Inventaire validé"), (status = 409, description = "Inventaire clos"))
)]
pub async fn validate(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<InventoryResponse>> {
    svc::validate(&state, &auth, id).await.map(Json)
}

/// POST /api/v1/inventories/{inventory_id}/cancel — Admin/Superuser, audité.
#[utoipa::path(
    post, path = "/inventories/{inventory_id}/cancel", tag = "stock", params(("inventory_id" = Uuid, Path)), request_body = CancelInventory,
    responses((status = 200, description = "Inventaire annulé"), (status = 409, description = "Inventaire clos"))
)]
pub async fn cancel(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<CancelInventory>,
) -> AppResult<Json<InventoryResponse>> {
    svc::cancel(&state, &auth, id, req).await.map(Json)
}
