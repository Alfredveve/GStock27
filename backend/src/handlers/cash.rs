use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    dto::{
        cash::{
            CashMovementParams, CloseSession, ManualMovement, OpenSession, SessionListParams,
            SessionResponse,
        },
        common::Page,
    },
    errors::AppResult,
    extract::{AppJson, AppQuery},
    middleware::auth::AuthUser,
    models::cash::{CashMovement, CashSession},
    services::cash_service as svc,
    state::AppState,
};

/// POST /api/v1/depots/{depot_id}/cash-sessions — ouvre la session de l'utilisateur courant.
#[utoipa::path(
    post, path = "/depots/{depot_id}/cash-sessions", tag = "cash", params(("depot_id" = Uuid, Path)), request_body = OpenSession,
    responses((status = 201, description = "Caisse ouverte"), (status = 409, description = "Session déjà ouverte"))
)]
pub async fn open(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppJson(req): AppJson<OpenSession>,
) -> AppResult<(StatusCode, Json<SessionResponse>)> {
    let s = svc::open(&state, &auth, depot_id, req).await?;
    Ok((StatusCode::CREATED, Json(s)))
}

/// GET /api/v1/depots/{depot_id}/cash-sessions?user_id&status — Staff : ses sessions uniquement.
#[utoipa::path(
    get, path = "/depots/{depot_id}/cash-sessions", tag = "cash", params(("depot_id" = Uuid, Path), SessionListParams),
    responses((status = 200, description = "Sessions de caisse"))
)]
pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<SessionListParams>,
) -> AppResult<Json<Page<CashSession>>> {
    svc::list(&state, &auth, depot_id, p).await.map(Json)
}

/// GET /api/v1/cash-sessions/current — session ouverte de l'utilisateur courant.
#[utoipa::path(
    get, path = "/cash-sessions/current", tag = "cash",
    responses((status = 200, description = "Session ouverte de l'utilisateur"), (status = 404, description = "Aucune session ouverte"))
)]
pub async fn current(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<SessionResponse>> {
    svc::current(&state, &auth).await.map(Json)
}

/// GET /api/v1/cash-sessions/{cash_session_id}
#[utoipa::path(
    get, path = "/cash-sessions/{cash_session_id}", tag = "cash", params(("cash_session_id" = Uuid, Path)),
    responses((status = 200, description = "Session et mouvements"), (status = 404, description = "Introuvable"))
)]
pub async fn get(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<SessionResponse>> {
    svc::get(&state, &auth, id).await.map(Json)
}

/// GET /api/v1/cash-sessions/{cash_session_id}/movements?limit&offset — journal paginé, plus récent d'abord.
#[utoipa::path(
    get, path = "/cash-sessions/{cash_session_id}/movements", tag = "cash",
    params(("cash_session_id" = Uuid, Path), CashMovementParams),
    responses((status = 200, description = "Mouvements de la session, plus récents d'abord"), (status = 404, description = "Introuvable"))
)]
pub async fn movements(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppQuery(p): AppQuery<CashMovementParams>,
) -> AppResult<Json<Page<CashMovement>>> {
    svc::movements(&state, &auth, id, p).await.map(Json)
}

/// POST /api/v1/cash-sessions/{cash_session_id}/movements — apport/retrait, motif obligatoire, audité.
#[utoipa::path(
    post, path = "/cash-sessions/{cash_session_id}/movements", tag = "cash", params(("cash_session_id" = Uuid, Path)), request_body = ManualMovement,
    responses((status = 200, description = "Apport ou retrait enregistré"), (status = 400, description = "Espèces insuffisantes ou saisie invalide"))
)]
pub async fn add_movement(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<ManualMovement>,
) -> AppResult<Json<SessionResponse>> {
    svc::add_movement(&state, &auth, id, req).await.map(Json)
}

/// POST /api/v1/cash-sessions/{cash_session_id}/close — comptage, écart calculé et audité.
#[utoipa::path(
    post, path = "/cash-sessions/{cash_session_id}/close", tag = "cash", params(("cash_session_id" = Uuid, Path)), request_body = CloseSession,
    responses((status = 200, description = "Caisse clôturée"), (status = 409, description = "Session déjà clôturée"))
)]
pub async fn close(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<CloseSession>,
) -> AppResult<Json<SessionResponse>> {
    svc::close(&state, &auth, id, req).await.map(Json)
}
