use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    dto::notification::{NotificationListParams, NotificationPage, ReadAllResult},
    errors::AppResult,
    extract::AppQuery,
    middleware::auth::AuthUser,
    services::notification_service as svc,
    state::AppState,
};

/// GET /api/v1/notifications?unread_only&limit&offset — notifications de l'utilisateur connecté.
#[utoipa::path(
    get, path = "/notifications", tag = "notifications", params(NotificationListParams),
    responses((status = 200, description = "Notifications et nombre de non lues"))
)]
pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    AppQuery(p): AppQuery<NotificationListParams>,
) -> AppResult<Json<NotificationPage>> {
    svc::list(&state, &auth, p).await.map(Json)
}

/// POST /api/v1/notifications/{notification_id}/read — marque lue (idempotent).
#[utoipa::path(
    post, path = "/notifications/{notification_id}/read", tag = "notifications",
    params(("notification_id" = Uuid, Path)),
    responses((status = 204, description = "Marquée lue"),
              (status = 404, description = "Absente ou à un autre utilisateur"))
)]
pub async fn read(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(notification_id): Path<Uuid>,
) -> AppResult<StatusCode> {
    svc::mark_read(&state, &auth, notification_id).await
}

/// POST /api/v1/notifications/read-all — marque toutes les notifications de l'utilisateur lues.
#[utoipa::path(
    post, path = "/notifications/read-all", tag = "notifications",
    responses((status = 200, description = "Nombre de notifications marquées lues"))
)]
pub async fn read_all(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<ReadAllResult>> {
    svc::mark_all_read(&state, &auth).await.map(Json)
}
