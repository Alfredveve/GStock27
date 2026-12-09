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
        purchase_order::{
            ClosePurchaseOrder, CreatePurchaseOrder, PurchaseOrderListParams,
            PurchaseOrderResponse, ReceivePurchaseOrder,
        },
    },
    errors::AppResult,
    extract::{AppJson, AppQuery},
    middleware::auth::AuthUser,
    models::purchase_order::PurchaseOrder,
    services::purchase_order_service::{self as svc, Finish},
    state::AppState,
};

fn created_or_replayed(created: bool, body: Value) -> (StatusCode, Json<Value>) {
    let status = if created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    (status, Json(body))
}

/// GET /api/v1/depots/{id}/purchase-orders?status&supplier_id&q&from&to&limit&offset
pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<PurchaseOrderListParams>,
) -> AppResult<Json<Page<PurchaseOrder>>> {
    svc::list(&state, &auth, depot_id, p).await.map(Json)
}

/// POST /api/v1/depots/{id}/purchase-orders — Admin/Superuser, idempotent. 201 / 200 au rejeu.
pub async fn create(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppJson(req): AppJson<CreatePurchaseOrder>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let (created, body) = svc::create(&state, &auth, depot_id, req).await?;
    Ok(created_or_replayed(created, body))
}

/// GET /api/v1/purchase-orders/{id}
pub async fn get(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<PurchaseOrderResponse>> {
    svc::get(&state, &auth, id).await.map(Json)
}

/// POST /api/v1/purchase-orders/{id}/receive — réception (achat lié), idempotente. 201 / 200 au rejeu.
pub async fn receive(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<ReceivePurchaseOrder>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let (created, body) = svc::receive(&state, &auth, id, req).await?;
    Ok(created_or_replayed(created, body))
}

/// POST /api/v1/purchase-orders/{id}/close — solde (reliquat abandonné), motif, audité.
pub async fn close(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<ClosePurchaseOrder>,
) -> AppResult<Json<PurchaseOrderResponse>> {
    svc::finish(&state, &auth, id, req, Finish::Close)
        .await
        .map(Json)
}

/// POST /api/v1/purchase-orders/{id}/cancel — annulation (rien reçu), motif, auditée.
pub async fn cancel(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<ClosePurchaseOrder>,
) -> AppResult<Json<PurchaseOrderResponse>> {
    svc::finish(&state, &auth, id, req, Finish::Cancel)
        .await
        .map(Json)
}
