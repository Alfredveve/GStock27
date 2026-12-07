use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde_json::Value;
use uuid::Uuid;

use crate::{
    dto::sale_return::{CreateSaleReturn, SaleReturnResponse},
    errors::AppResult,
    extract::AppJson,
    middleware::auth::AuthUser,
    services::sale_return_service as svc,
    state::AppState,
};

/// POST /api/v1/sales/{id}/returns — retour partiel idempotent (201, rejeu 200).
pub async fn create(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(sale_id): Path<Uuid>,
    AppJson(req): AppJson<CreateSaleReturn>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let (created, body) = svc::create(&state, &auth, sale_id, req).await?;
    let status = if created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(body)))
}

/// GET /api/v1/sales/{id}/returns
pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(sale_id): Path<Uuid>,
) -> AppResult<Json<Vec<SaleReturnResponse>>> {
    svc::list(&state, &auth, sale_id).await.map(Json)
}
