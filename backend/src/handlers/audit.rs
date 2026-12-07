use axum::{Json, extract::State};

use crate::{
    dto::{audit::AuditListParams, common::Page},
    errors::AppResult,
    extract::AppQuery,
    middleware::auth::AuthUser,
    models::audit::AuditLogView,
    services::audit_service as svc,
    state::AppState,
};

/// GET /api/v1/audit-logs?depot_id&user_id&category&action&entity_type&entity_id&from&to&limit&offset
pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    AppQuery(p): AppQuery<AuditListParams>,
) -> AppResult<Json<Page<AuditLogView>>> {
    svc::list(&state, &auth, p).await.map(Json)
}
