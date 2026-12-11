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
        treasury::{CreateBankAccount, CreateTransfer, ManualEntry, MovementParams, UpdateAccount},
    },
    errors::AppResult,
    extract::{AppJson, AppQuery},
    middleware::auth::AuthUser,
    models::treasury::{TreasuryAccount, TreasuryMovement},
    services::treasury_service as svc,
    state::AppState,
};

fn created((new, body): (bool, Value)) -> (StatusCode, Json<Value>) {
    let status = if new {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    (status, Json(body))
}

/// GET /api/v1/treasury/accounts — Admin/Superuser (coffres de ses dépôts + banques).
#[utoipa::path(
    get, path = "/treasury/accounts", tag = "treasury",
    responses((status = 200, description = "Comptes visibles"))
)]
pub async fn list_accounts(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<TreasuryAccount>>> {
    svc::list_accounts(&state, &auth).await.map(Json)
}

/// POST /api/v1/treasury/accounts — compte bancaire (Admin).
#[utoipa::path(
    post, path = "/treasury/accounts", tag = "treasury", request_body = CreateBankAccount,
    responses((status = 201, description = "Compte bancaire créé"))
)]
pub async fn create_bank(
    State(state): State<AppState>,
    auth: AuthUser,
    AppJson(req): AppJson<CreateBankAccount>,
) -> AppResult<(StatusCode, Json<TreasuryAccount>)> {
    let acc = svc::create_bank(&state, &auth, req).await?;
    Ok((StatusCode::CREATED, Json(acc)))
}

/// PATCH /api/v1/treasury/accounts/{account_id} — Admin.
#[utoipa::path(
    patch, path = "/treasury/accounts/{account_id}", tag = "treasury", params(("account_id" = Uuid, Path)), request_body = UpdateAccount,
    responses((status = 200, description = "Compte modifié"), (status = 404, description = "Introuvable"))
)]
pub async fn update_account(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<UpdateAccount>,
) -> AppResult<Json<TreasuryAccount>> {
    svc::update_account(&state, &auth, id, req).await.map(Json)
}

/// GET /api/v1/treasury/accounts/{account_id}/movements
#[utoipa::path(
    get, path = "/treasury/accounts/{account_id}/movements", tag = "treasury", params(("account_id" = Uuid, Path), MovementParams),
    responses((status = 200, description = "Journal du compte"))
)]
pub async fn movements(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppQuery(p): AppQuery<MovementParams>,
) -> AppResult<Json<Page<TreasuryMovement>>> {
    svc::movements(&state, &auth, id, p).await.map(Json)
}

/// POST /api/v1/treasury/accounts/{account_id}/entries — banque manuelle / ajustement (Admin).
#[utoipa::path(
    post, path = "/treasury/accounts/{account_id}/entries", tag = "treasury", params(("account_id" = Uuid, Path)), request_body = ManualEntry,
    responses((status = 201, description = "Écriture enregistrée"), (status = 200, description = "Rejeu idempotent"), (status = 400, description = "Saisie invalide"))
)]
pub async fn manual_entry(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<ManualEntry>,
) -> AppResult<(StatusCode, Json<Value>)> {
    svc::manual_entry(&state, &auth, id, req).await.map(created)
}

/// POST /api/v1/treasury/transfers — versement coffre ↔ banque.
#[utoipa::path(
    post, path = "/treasury/transfers", tag = "treasury", request_body = CreateTransfer,
    responses((status = 201, description = "Versement effectué"), (status = 200, description = "Rejeu idempotent"), (status = 400, description = "Solde insuffisant ou saisie invalide"))
)]
pub async fn transfer(
    State(state): State<AppState>,
    auth: AuthUser,
    AppJson(req): AppJson<CreateTransfer>,
) -> AppResult<(StatusCode, Json<Value>)> {
    svc::transfer(&state, &auth, req).await.map(created)
}
