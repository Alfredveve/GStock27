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
        expense::{
            CancelExpense, CreateExpense, ExpenseListParams, ExpenseSummary, SaveCategory,
            SummaryParams,
        },
    },
    errors::AppResult,
    extract::{AppJson, AppQuery},
    middleware::auth::AuthUser,
    models::expense::{ExpenseCategory, ExpenseView},
    services::expense_service as svc,
    state::AppState,
};

/// GET /api/v1/expense-categories — Admin/Superuser.
#[utoipa::path(
    get, path = "/expense-categories", tag = "expenses",
    responses((status = 200, description = "Catégories"))
)]
pub async fn categories(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<ExpenseCategory>>> {
    svc::categories(&state, &auth).await.map(Json)
}

/// POST /api/v1/expense-categories — Admin.
#[utoipa::path(
    post, path = "/expense-categories", tag = "expenses", request_body = SaveCategory,
    responses((status = 201, description = "Catégorie créée"))
)]
pub async fn create_category(
    State(state): State<AppState>,
    auth: AuthUser,
    AppJson(req): AppJson<SaveCategory>,
) -> AppResult<(StatusCode, Json<ExpenseCategory>)> {
    let c = svc::create_category(&state, &auth, req).await?;
    Ok((StatusCode::CREATED, Json(c)))
}

/// PATCH /api/v1/expense-categories/{expense_category_id} — Admin.
#[utoipa::path(
    patch, path = "/expense-categories/{expense_category_id}", tag = "expenses", params(("expense_category_id" = Uuid, Path)), request_body = SaveCategory,
    responses((status = 200, description = "Catégorie modifiée"))
)]
pub async fn update_category(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<SaveCategory>,
) -> AppResult<Json<ExpenseCategory>> {
    svc::update_category(&state, &auth, id, req).await.map(Json)
}

/// POST /api/v1/depots/{depot_id}/expenses — idempotente.
#[utoipa::path(
    post, path = "/depots/{depot_id}/expenses", tag = "expenses", params(("depot_id" = Uuid, Path)), request_body = CreateExpense,
    responses((status = 201, description = "Dépense enregistrée"), (status = 200, description = "Rejeu idempotent"), (status = 400, description = "Solde insuffisant ou saisie invalide"))
)]
pub async fn create(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppJson(req): AppJson<CreateExpense>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let (new, body) = svc::create(&state, &auth, depot_id, req).await?;
    let status = if new {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(body)))
}

/// GET /api/v1/depots/{depot_id}/expenses
#[utoipa::path(
    get, path = "/depots/{depot_id}/expenses", tag = "expenses", params(("depot_id" = Uuid, Path), ExpenseListParams),
    responses((status = 200, description = "Dépenses"))
)]
pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<ExpenseListParams>,
) -> AppResult<Json<Page<ExpenseView>>> {
    svc::list(&state, &auth, depot_id, p).await.map(Json)
}

/// GET /api/v1/depots/{depot_id}/expenses/summary
#[utoipa::path(
    get, path = "/depots/{depot_id}/expenses/summary", tag = "expenses", params(("depot_id" = Uuid, Path), SummaryParams),
    responses((status = 200, description = "Synthèse par catégorie"))
)]
pub async fn summary(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<SummaryParams>,
) -> AppResult<Json<ExpenseSummary>> {
    svc::summary(&state, &auth, depot_id, p).await.map(Json)
}

/// GET /api/v1/expenses/{expense_id}
#[utoipa::path(
    get, path = "/expenses/{expense_id}", tag = "expenses", params(("expense_id" = Uuid, Path)),
    responses((status = 200, description = "Dépense"), (status = 404, description = "Introuvable"))
)]
pub async fn get(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ExpenseView>> {
    svc::get(&state, &auth, id).await.map(Json)
}

/// POST /api/v1/expenses/{expense_id}/cancel
#[utoipa::path(
    post, path = "/expenses/{expense_id}/cancel", tag = "expenses", params(("expense_id" = Uuid, Path)), request_body = CancelExpense,
    responses((status = 200, description = "Dépense annulée"), (status = 409, description = "Déjà annulée"))
)]
pub async fn cancel(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<CancelExpense>,
) -> AppResult<Json<ExpenseView>> {
    svc::cancel(&state, &auth, id, req).await.map(Json)
}
