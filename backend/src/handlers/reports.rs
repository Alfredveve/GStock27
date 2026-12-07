use axum::{
    Json,
    extract::{Path, State},
};
use uuid::Uuid;

use crate::{
    dto::report::{Dashboard, PeriodParams, SalesReport, SalesReportParams},
    errors::AppResult,
    extract::AppQuery,
    middleware::auth::AuthUser,
    services::report_service as svc,
    state::AppState,
};

/// GET /api/v1/depots/{id}/dashboard?from&to&tz — Admin/Superuser.
pub async fn dashboard(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<PeriodParams>,
) -> AppResult<Json<Dashboard>> {
    svc::dashboard(&state, &auth, depot_id, p).await.map(Json)
}

/// GET /api/v1/depots/{id}/reports/sales?group_by=day|product|seller&from&to&tz — Admin/Superuser.
pub async fn sales(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<SalesReportParams>,
) -> AppResult<Json<SalesReport>> {
    svc::sales_report(&state, &auth, depot_id, p)
        .await
        .map(Json)
}
