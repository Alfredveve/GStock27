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

/// GET /api/v1/depots/{depot_id}/purchase-orders?status&supplier_id&q&from&to&limit&offset
#[utoipa::path(
    get, path = "/depots/{depot_id}/purchase-orders", tag = "purchases", params(("depot_id" = Uuid, Path), PurchaseOrderListParams),
    responses((status = 200, description = "Commandes fournisseurs"))
)]
pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<PurchaseOrderListParams>,
) -> AppResult<Json<Page<PurchaseOrder>>> {
    svc::list(&state, &auth, depot_id, p).await.map(Json)
}

/// POST /api/v1/depots/{depot_id}/purchase-orders — Admin/Superuser, idempotent. 201 / 200 au rejeu.
#[utoipa::path(
    post, path = "/depots/{depot_id}/purchase-orders", tag = "purchases", params(("depot_id" = Uuid, Path)), request_body = CreatePurchaseOrder,
    responses((status = 201, description = "Commande créée"), (status = 200, description = "Rejeu idempotent"))
)]
pub async fn create(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppJson(req): AppJson<CreatePurchaseOrder>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let (created, body) = svc::create(&state, &auth, depot_id, req).await?;
    Ok(created_or_replayed(created, body))
}

/// GET /api/v1/purchase-orders/{purchase_order_id}
#[utoipa::path(
    get, path = "/purchase-orders/{purchase_order_id}", tag = "purchases", params(("purchase_order_id" = Uuid, Path)),
    responses((status = 200, description = "Commande"), (status = 404, description = "Introuvable"))
)]
pub async fn get(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<PurchaseOrderResponse>> {
    svc::get(&state, &auth, id).await.map(Json)
}

/// POST /api/v1/purchase-orders/{purchase_order_id}/receive — réception (achat lié), idempotente. 201 / 200 au rejeu.
#[utoipa::path(
    post, path = "/purchase-orders/{purchase_order_id}/receive", tag = "purchases", params(("purchase_order_id" = Uuid, Path)), request_body = ReceivePurchaseOrder,
    responses((status = 201, description = "Réception enregistrée (achat)"), (status = 200, description = "Rejeu idempotent"), (status = 409, description = "Commande non réceptionnable"))
)]
pub async fn receive(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<ReceivePurchaseOrder>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let (created, body) = svc::receive(&state, &auth, id, req).await?;
    Ok(created_or_replayed(created, body))
}

/// POST /api/v1/purchase-orders/{purchase_order_id}/close — solde (reliquat abandonné), motif, audité.
#[utoipa::path(
    post, path = "/purchase-orders/{purchase_order_id}/close", tag = "purchases", params(("purchase_order_id" = Uuid, Path)), request_body = ClosePurchaseOrder,
    responses((status = 200, description = "Commande soldée"), (status = 409, description = "Statut incompatible"))
)]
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

/// POST /api/v1/purchase-orders/{purchase_order_id}/cancel — annulation (rien reçu), motif, auditée.
#[utoipa::path(
    post, path = "/purchase-orders/{purchase_order_id}/cancel", tag = "purchases", params(("purchase_order_id" = Uuid, Path)), request_body = ClosePurchaseOrder,
    responses((status = 200, description = "Commande annulée"), (status = 409, description = "Statut incompatible"))
)]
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
