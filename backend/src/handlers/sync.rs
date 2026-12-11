use axum::{
    Json,
    extract::{Path, State},
};
use uuid::Uuid;

use crate::{
    dto::sync::{SyncPush, SyncPushResponse},
    errors::AppResult,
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
