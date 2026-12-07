use axum::{
    Json,
    extract::{Path, State},
};
use serde_json::Value;
use uuid::Uuid;

use crate::{
    dto::{
        common::Page,
        stock::{
            AdjustmentRequest, MovementListParams, StockListParams, StockView, ThresholdRequest,
        },
    },
    errors::AppResult,
    extract::{AppJson, AppQuery},
    middleware::auth::AuthUser,
    models::stock::Movement,
    services::stock_service as svc,
    state::AppState,
};

/// GET /api/v1/depots/{id}/stock?product_id&low_only&limit&offset
pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<StockListParams>,
) -> AppResult<Json<Page<StockView>>> {
    svc::list(&state, &auth, depot_id, p).await.map(Json)
}

/// GET /api/v1/depots/{id}/stock/movements?product_id&limit&offset
pub async fn movements(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<MovementListParams>,
) -> AppResult<Json<Page<Movement>>> {
    svc::movements(&state, &auth, depot_id, p).await.map(Json)
}

/// POST /api/v1/depots/{id}/stock/adjustments — Admin/Superuser, idempotent.
pub async fn adjust(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppJson(req): AppJson<AdjustmentRequest>,
) -> AppResult<Json<Value>> {
    svc::adjust(&state, &auth, depot_id, req).await.map(Json)
}

/// PUT /api/v1/depots/{id}/stock/{product_id}/threshold — Admin/Superuser.
pub async fn set_threshold(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((depot_id, product_id)): Path<(Uuid, Uuid)>,
    AppJson(req): AppJson<ThresholdRequest>,
) -> AppResult<Json<StockView>> {
    svc::set_threshold(&state, &auth, depot_id, product_id, req)
        .await
        .map(Json)
}
