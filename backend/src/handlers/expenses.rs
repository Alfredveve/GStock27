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
pub async fn categories(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<ExpenseCategory>>> {
    svc::categories(&state, &auth).await.map(Json)
}

/// POST /api/v1/expense-categories — Admin.
pub async fn create_category(
    State(state): State<AppState>,
    auth: AuthUser,
    AppJson(req): AppJson<SaveCategory>,
) -> AppResult<(StatusCode, Json<ExpenseCategory>)> {
    let c = svc::create_category(&state, &auth, req).await?;
    Ok((StatusCode::CREATED, Json(c)))
}

/// PATCH /api/v1/expense-categories/{id} — Admin.
pub async fn update_category(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<SaveCategory>,
) -> AppResult<Json<ExpenseCategory>> {
    svc::update_category(&state, &auth, id, req).await.map(Json)
}

/// POST /api/v1/depots/{id}/expenses — idempotente.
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

/// GET /api/v1/depots/{id}/expenses
pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<ExpenseListParams>,
) -> AppResult<Json<Page<ExpenseView>>> {
    svc::list(&state, &auth, depot_id, p).await.map(Json)
}

/// GET /api/v1/depots/{id}/expenses/summary
pub async fn summary(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<SummaryParams>,
) -> AppResult<Json<ExpenseSummary>> {
    svc::summary(&state, &auth, depot_id, p).await.map(Json)
}

/// GET /api/v1/expenses/{id}
pub async fn get(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ExpenseView>> {
    svc::get(&state, &auth, id).await.map(Json)
}

/// POST /api/v1/expenses/{id}/cancel
pub async fn cancel(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<CancelExpense>,
) -> AppResult<Json<ExpenseView>> {
    svc::cancel(&state, &auth, id, req).await.map(Json)
}
