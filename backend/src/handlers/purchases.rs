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
        customer::LedgerParams,
        purchase::{
            CreatePurchase, CreateSupplier, PurchaseListParams, PurchaseResponse,
            SupplierListParams, SupplierPayment, UpdateSupplier,
        },
    },
    errors::AppResult,
    extract::{AppJson, AppQuery},
    middleware::auth::AuthUser,
    models::purchase::{PurchaseSummary, Supplier, SupplierLedgerEntry},
    services::purchase_service as svc,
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

/// GET /api/v1/suppliers?search&with_balance&updated_since&limit&offset
#[utoipa::path(
    get, path = "/suppliers", tag = "purchases", params(SupplierListParams),
    responses((status = 200, description = "Fournisseurs"))
)]
pub async fn list_suppliers(
    State(state): State<AppState>,
    _auth: AuthUser,
    AppQuery(p): AppQuery<SupplierListParams>,
) -> AppResult<Json<Page<Supplier>>> {
    svc::list_suppliers(&state, p).await.map(Json)
}

/// POST /api/v1/suppliers — Admin/Superuser.
#[utoipa::path(
    post, path = "/suppliers", tag = "purchases", request_body = CreateSupplier,
    responses((status = 201, description = "Fournisseur créé"))
)]
pub async fn create_supplier(
    State(state): State<AppState>,
    auth: AuthUser,
    AppJson(req): AppJson<CreateSupplier>,
) -> AppResult<(StatusCode, Json<Supplier>)> {
    let s = svc::create_supplier(&state, &auth, req).await?;
    Ok((StatusCode::CREATED, Json(s)))
}

/// GET /api/v1/suppliers/{supplier_id}
#[utoipa::path(
    get, path = "/suppliers/{supplier_id}", tag = "purchases", params(("supplier_id" = Uuid, Path)),
    responses((status = 200, description = "Fournisseur"), (status = 404, description = "Introuvable"))
)]
pub async fn get_supplier(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Supplier>> {
    svc::get_supplier(&state, id).await.map(Json)
}

/// PATCH /api/v1/suppliers/{supplier_id} — Admin/Superuser.
#[utoipa::path(
    patch, path = "/suppliers/{supplier_id}", tag = "purchases", params(("supplier_id" = Uuid, Path)), request_body = UpdateSupplier,
    responses((status = 200, description = "Fournisseur modifié"), (status = 404, description = "Introuvable"))
)]
pub async fn update_supplier(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<UpdateSupplier>,
) -> AppResult<Json<Supplier>> {
    svc::update_supplier(&state, &auth, id, req).await.map(Json)
}

/// GET /api/v1/suppliers/{supplier_id}/ledger — grand livre, plus récent d'abord.
#[utoipa::path(
    get, path = "/suppliers/{supplier_id}/ledger", tag = "purchases", params(("supplier_id" = Uuid, Path), LedgerParams),
    responses((status = 200, description = "Grand livre fournisseur"))
)]
pub async fn ledger(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
    AppQuery(p): AppQuery<LedgerParams>,
) -> AppResult<Json<Page<SupplierLedgerEntry>>> {
    svc::ledger(&state, id, p).await.map(Json)
}

/// POST /api/v1/suppliers/{supplier_id}/payments — règlement idempotent, audité. 201 / 200 au rejeu.
#[utoipa::path(
    post, path = "/suppliers/{supplier_id}/payments", tag = "purchases", params(("supplier_id" = Uuid, Path)), request_body = SupplierPayment,
    responses((status = 201, description = "Paiement enregistré"), (status = 200, description = "Rejeu idempotent"), (status = 400, description = "Montant supérieur au solde dû"))
)]
pub async fn pay(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<SupplierPayment>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let (created, body) = svc::pay(&state, &auth, id, req).await?;
    Ok(created_or_replayed(created, body))
}

/// GET /api/v1/depots/{depot_id}/purchases?from&to&supplier_id&limit&offset
#[utoipa::path(
    get, path = "/depots/{depot_id}/purchases", tag = "purchases", params(("depot_id" = Uuid, Path), PurchaseListParams),
    responses((status = 200, description = "Achats"))
)]
pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<PurchaseListParams>,
) -> AppResult<Json<Page<PurchaseSummary>>> {
    svc::list(&state, &auth, depot_id, p).await.map(Json)
}

/// POST /api/v1/depots/{depot_id}/purchases — achat réceptionné, idempotent. 201 / 200 au rejeu.
#[utoipa::path(
    post, path = "/depots/{depot_id}/purchases", tag = "purchases", params(("depot_id" = Uuid, Path)), request_body = CreatePurchase,
    responses((status = 201, description = "Achat réceptionné"), (status = 200, description = "Rejeu idempotent"), (status = 400, description = "Saisie invalide"))
)]
pub async fn create(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppJson(req): AppJson<CreatePurchase>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let (created, body) = svc::create(&state, &auth, depot_id, req).await?;
    Ok(created_or_replayed(created, body))
}

/// GET /api/v1/purchases/{purchase_id}
#[utoipa::path(
    get, path = "/purchases/{purchase_id}", tag = "purchases", params(("purchase_id" = Uuid, Path)),
    responses((status = 200, description = "Achat"), (status = 404, description = "Introuvable"))
)]
pub async fn get(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<PurchaseResponse>> {
    svc::get(&state, &auth, id).await.map(Json)
}
