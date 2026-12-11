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
        customer::{
            CreateCustomer, CustomerListParams, CustomerPayment, LedgerParams, UpdateCustomer,
        },
    },
    errors::AppResult,
    extract::{AppJson, AppQuery},
    middleware::auth::AuthUser,
    models::customer::{Customer, LedgerEntry},
    services::customer_service as svc,
    state::AppState,
};

/// GET /api/v1/customers?search&with_balance&updated_since&limit&offset
#[utoipa::path(
    get, path = "/customers", tag = "customers", params(CustomerListParams),
    responses((status = 200, description = "Clients"))
)]
pub async fn list(
    State(state): State<AppState>,
    _auth: AuthUser,
    AppQuery(p): AppQuery<CustomerListParams>,
) -> AppResult<Json<Page<Customer>>> {
    svc::list(&state, p).await.map(Json)
}

/// POST /api/v1/customers — plafond de crédit non nul : Admin/Superuser.
#[utoipa::path(
    post, path = "/customers", tag = "customers", request_body = CreateCustomer,
    responses((status = 201, description = "Client créé"), (status = 400, description = "Saisie invalide"))
)]
pub async fn create(
    State(state): State<AppState>,
    auth: AuthUser,
    AppJson(req): AppJson<CreateCustomer>,
) -> AppResult<(StatusCode, Json<Customer>)> {
    let c = svc::create(&state, &auth, req).await?;
    Ok((StatusCode::CREATED, Json(c)))
}

/// GET /api/v1/customers/{customer_id}
#[utoipa::path(
    get, path = "/customers/{customer_id}", tag = "customers", params(("customer_id" = Uuid, Path)),
    responses((status = 200, description = "Client"), (status = 404, description = "Introuvable"))
)]
pub async fn get(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Customer>> {
    svc::get(&state, id).await.map(Json)
}

/// PATCH /api/v1/customers/{customer_id} — plafond / activation : Admin/Superuser, audités.
#[utoipa::path(
    patch, path = "/customers/{customer_id}", tag = "customers", params(("customer_id" = Uuid, Path)), request_body = UpdateCustomer,
    responses((status = 200, description = "Client modifié"), (status = 404, description = "Introuvable"))
)]
pub async fn update(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<UpdateCustomer>,
) -> AppResult<Json<Customer>> {
    svc::update(&state, &auth, id, req).await.map(Json)
}

/// GET /api/v1/customers/{customer_id}/ledger — grand livre, plus récent d'abord.
#[utoipa::path(
    get, path = "/customers/{customer_id}/ledger", tag = "customers", params(("customer_id" = Uuid, Path), LedgerParams),
    responses((status = 200, description = "Grand livre client"))
)]
pub async fn ledger(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
    AppQuery(p): AppQuery<LedgerParams>,
) -> AppResult<Json<Page<LedgerEntry>>> {
    svc::ledger(&state, id, p).await.map(Json)
}

/// POST /api/v1/customers/{customer_id}/payments — règlement idempotent. 201 / 200 au rejeu.
#[utoipa::path(
    post, path = "/customers/{customer_id}/payments", tag = "customers", params(("customer_id" = Uuid, Path)), request_body = CustomerPayment,
    responses((status = 201, description = "Règlement enregistré"), (status = 200, description = "Rejeu idempotent"), (status = 400, description = "Montant supérieur au solde dû"))
)]
pub async fn pay(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<CustomerPayment>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let (created, body) = svc::pay(&state, &auth, id, req).await?;
    let status = if created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(body)))
}
