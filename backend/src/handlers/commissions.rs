use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde_json::Value;
use uuid::Uuid;

use crate::{
    dto::commission::{
        CommissionList, CommissionStatement, MonthParams, PayCommission, SetCommissionRate,
    },
    errors::AppResult,
    extract::{AppJson, AppQuery},
    middleware::auth::AuthUser,
    models::commission::CommissionRate,
    services::commission_service as svc,
    state::AppState,
};

/// PUT /api/v1/users/{id}/commission-rate — Admin, audité.
pub async fn set_rate(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<SetCommissionRate>,
) -> AppResult<Json<CommissionRate>> {
    svc::set_rate(&state, &auth, id, req).await.map(Json)
}

/// GET /api/v1/users/{id}/commission-rates — Admin ou l'utilisateur lui-même.
pub async fn rates(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Vec<CommissionRate>>> {
    svc::rates(&state, &auth, id).await.map(Json)
}

/// GET /api/v1/depots/{id}/commissions?month=YYYY-MM — Admin/Superuser.
pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<MonthParams>,
) -> AppResult<Json<CommissionList>> {
    svc::list(&state, &auth, depot_id, &p.month).await.map(Json)
}

/// GET /api/v1/depots/{id}/commissions/{seller_id}?month=YYYY-MM — Admin/Superuser ou le vendeur.
pub async fn statement(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((depot_id, seller_id)): Path<(Uuid, Uuid)>,
    AppQuery(p): AppQuery<MonthParams>,
) -> AppResult<Json<CommissionStatement>> {
    svc::statement(&state, &auth, depot_id, seller_id, &p.month)
        .await
        .map(Json)
}

/// POST /api/v1/depots/{id}/commissions/{seller_id}/payouts — versement en espèces, idempotent.
pub async fn pay(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((depot_id, seller_id)): Path<(Uuid, Uuid)>,
    AppJson(req): AppJson<PayCommission>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let (created, body) = svc::pay(&state, &auth, depot_id, seller_id, req).await?;
    let status = if created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(body)))
}
