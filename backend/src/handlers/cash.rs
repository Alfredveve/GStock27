use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    dto::{
        cash::{CloseSession, ManualMovement, OpenSession, SessionListParams, SessionResponse},
        common::Page,
    },
    errors::AppResult,
    extract::{AppJson, AppQuery},
    middleware::auth::AuthUser,
    models::cash::CashSession,
    services::cash_service as svc,
    state::AppState,
};

/// POST /api/v1/depots/{id}/cash-sessions — ouvre la session de l'utilisateur courant.
pub async fn open(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppJson(req): AppJson<OpenSession>,
) -> AppResult<(StatusCode, Json<SessionResponse>)> {
    let s = svc::open(&state, &auth, depot_id, req).await?;
    Ok((StatusCode::CREATED, Json(s)))
}

/// GET /api/v1/depots/{id}/cash-sessions?user_id&status — Staff : ses sessions uniquement.
pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<SessionListParams>,
) -> AppResult<Json<Page<CashSession>>> {
    svc::list(&state, &auth, depot_id, p).await.map(Json)
}

/// GET /api/v1/cash-sessions/current — session ouverte de l'utilisateur courant.
pub async fn current(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<SessionResponse>> {
    svc::current(&state, &auth).await.map(Json)
}

/// GET /api/v1/cash-sessions/{id}
pub async fn get(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<SessionResponse>> {
    svc::get(&state, &auth, id).await.map(Json)
}

/// POST /api/v1/cash-sessions/{id}/movements — apport/retrait, motif obligatoire, audité.
pub async fn add_movement(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<ManualMovement>,
) -> AppResult<Json<SessionResponse>> {
    svc::add_movement(&state, &auth, id, req).await.map(Json)
}

/// POST /api/v1/cash-sessions/{id}/close — comptage, écart calculé et audité.
pub async fn close(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<CloseSession>,
) -> AppResult<Json<SessionResponse>> {
    svc::close(&state, &auth, id, req).await.map(Json)
}
