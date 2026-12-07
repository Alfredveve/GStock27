use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde_json::Value;
use uuid::Uuid;

use crate::{
    dto::{
        common::Page,
        sale::{CancelSale, CreateSale, SaleListParams, SaleResponse},
    },
    errors::AppResult,
    extract::{AppJson, AppQuery},
    middleware::auth::AuthUser,
    models::sale::SaleSummary,
    services::sale_service as svc,
    state::AppState,
};

/// POST /api/v1/depots/{id}/sales — vente POS. 201 à la création, 200 au rejeu idempotent.
pub async fn create(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppJson(req): AppJson<CreateSale>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let (created, body) = svc::create(&state, &auth, depot_id, req).await?;
    let status = if created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(body)))
}

/// GET /api/v1/depots/{id}/sales?from&to&seller_id&status&q&limit&offset
pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<SaleListParams>,
) -> AppResult<Json<Page<SaleSummary>>> {
    svc::list(&state, &auth, depot_id, p).await.map(Json)
}

/// POST /api/v1/sales/{id}/cancel — Admin/Superuser, motif obligatoire, audité.
pub async fn cancel(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<CancelSale>,
) -> AppResult<Json<SaleResponse>> {
    svc::cancel(&state, &auth, id, req).await.map(Json)
}

/// GET /api/v1/sales/{id}
pub async fn get(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<SaleResponse>> {
    svc::get(&state, &auth, id).await.map(Json)
}
