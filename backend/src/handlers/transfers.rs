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
        transfer::{CreateTransfer, TransferListParams, TransferResponse},
    },
    errors::AppResult,
    extract::{AppJson, AppQuery},
    middleware::auth::AuthUser,
    models::transfer::Transfer,
    services::transfer_service as svc,
    state::AppState,
};

/// GET /api/v1/depots/{depot_id}/transfers?direction=outgoing|incoming&from&to&limit&offset
#[utoipa::path(
    get, path = "/depots/{depot_id}/transfers", tag = "stock", params(("depot_id" = Uuid, Path), TransferListParams),
    responses((status = 200, description = "Transferts"))
)]
pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<TransferListParams>,
) -> AppResult<Json<Page<Transfer>>> {
    svc::list(&state, &auth, depot_id, p).await.map(Json)
}

/// POST /api/v1/depots/{depot_id}/transfers — Admin/Superuser, accès aux deux dépôts. 201 / 200 au rejeu.
#[utoipa::path(
    post, path = "/depots/{depot_id}/transfers", tag = "stock", params(("depot_id" = Uuid, Path)), request_body = CreateTransfer,
    responses((status = 201, description = "Transfert effectué"), (status = 200, description = "Rejeu idempotent"), (status = 400, description = "Stock insuffisant"))
)]
pub async fn create(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppJson(req): AppJson<CreateTransfer>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let (created, body) = svc::create(&state, &auth, depot_id, req).await?;
    let status = if created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(body)))
}

/// GET /api/v1/transfers/{transfer_id}
#[utoipa::path(
    get, path = "/transfers/{transfer_id}", tag = "stock", params(("transfer_id" = Uuid, Path)),
    responses((status = 200, description = "Transfert"), (status = 404, description = "Introuvable"))
)]
pub async fn get(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<TransferResponse>> {
    svc::get(&state, &auth, id).await.map(Json)
}
