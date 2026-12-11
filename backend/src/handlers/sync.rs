use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use uuid::Uuid;

use crate::{
    dto::sync::{SyncPush, SyncPushResponse, SyncSnapshot},
    errors::{AppError, AppResult},
    extract::AppJson,
    middleware::auth::AuthUser,
    services::sync_service as svc,
    state::AppState,
};

/// POST /api/v1/depots/{depot_id}/sync/push — ventes encaissées hors ligne, 1 à 50 par lot,
/// statut par vente (appliquée, appliquée avec stock manquant, rejetée).
#[utoipa::path(
    post, path = "/depots/{depot_id}/sync/push", tag = "sync", params(("depot_id" = Uuid, Path)), request_body = SyncPush,
    responses((status = 200, description = "Résultat par opération", body = SyncPushResponse), (status = 400, description = "Lot vide ou de plus de 50 opérations"), (status = 403, description = "Pas d'accès au dépôt"))
)]
pub async fn push(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppJson(req): AppJson<SyncPush>,
) -> AppResult<Json<SyncPushResponse>> {
    svc::push(&state, &auth, depot_id, req).await.map(Json)
}

/// GET /api/v1/depots/{depot_id}/sync/snapshot — instantané de la caisse (catalogue, prix,
/// emballages, stock, clients), sans coûts ni soldes. `ETag` ; `If-None-Match` égal → 304.
#[utoipa::path(
    get, path = "/depots/{depot_id}/sync/snapshot", tag = "sync", params(("depot_id" = Uuid, Path)),
    responses((status = 200, description = "Instantané du dépôt", body = SyncSnapshot), (status = 304, description = "Inchangé depuis l'ETag fourni"), (status = 403, description = "Pas d'accès au dépôt"))
)]
pub async fn snapshot(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    headers: HeaderMap,
) -> AppResult<Response> {
    let (snap, etag) = svc::snapshot(&state, &auth, depot_id).await?;
    let etag_value = HeaderValue::from_str(&etag)
        .map_err(|e| AppError::Internal(format!("ETag invalide : {e}")))?;
    let cache = (header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    let unchanged = headers
        .get(header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.split(',').any(|t| t.trim() == etag));
    if unchanged {
        return Ok((
            StatusCode::NOT_MODIFIED,
            [(header::ETAG, etag_value), cache],
        )
            .into_response());
    }
    Ok(([(header::ETAG, etag_value), cache], Json(snap)).into_response())
}
