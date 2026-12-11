use axum::{
    Json,
    extract::{Path, State},
    http::header,
    response::IntoResponse,
};
use uuid::Uuid;

use crate::{
    dto::report::{
        Dashboard, PeriodParams, SalesExportParams, SalesReport, SalesReportParams,
        StockExportParams,
    },
    errors::AppResult,
    extract::AppQuery,
    middleware::auth::AuthUser,
    services::{report_export_service as svc_export, report_service as svc},
    state::AppState,
};

/// GET /api/v1/depots/{depot_id}/dashboard?from&to&tz — Admin/Superuser.
#[utoipa::path(
    get, path = "/depots/{depot_id}/dashboard", tag = "reports", params(("depot_id" = Uuid, Path), PeriodParams),
    responses((status = 200, description = "Tableau de bord"))
)]
pub async fn dashboard(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<PeriodParams>,
) -> AppResult<Json<Dashboard>> {
    svc::dashboard(&state, &auth, depot_id, p).await.map(Json)
}

/// GET /api/v1/depots/{depot_id}/reports/sales?group_by=day|product|seller&from&to&tz — Admin/Superuser.
#[utoipa::path(
    get, path = "/depots/{depot_id}/reports/sales", tag = "reports", params(("depot_id" = Uuid, Path), SalesReportParams),
    responses((status = 200, description = "Rapport des ventes"))
)]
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

pub fn attachment(f: svc_export::ExportFile) -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, f.content_type.to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{}\"", f.filename),
            ),
            (header::CACHE_CONTROL, "no-store".to_string()),
        ],
        f.bytes,
    )
}

/// GET /api/v1/depots/{depot_id}/reports/sales/export?format=xlsx|pdf&group_by&from&to&tz — Admin/Superuser.
#[utoipa::path(
    get, path = "/depots/{depot_id}/reports/sales/export", tag = "reports", params(("depot_id" = Uuid, Path), SalesExportParams),
    responses((status = 200, description = "Export XLSX ou PDF"))
)]
pub async fn export_sales(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<SalesExportParams>,
) -> AppResult<impl IntoResponse> {
    svc_export::sales(&state, &auth, depot_id, p)
        .await
        .map(attachment)
}

/// GET /api/v1/depots/{depot_id}/reports/stock/export?format=xlsx|pdf&low_only — Admin/Superuser.
#[utoipa::path(
    get, path = "/depots/{depot_id}/reports/stock/export", tag = "reports", params(("depot_id" = Uuid, Path), StockExportParams),
    responses((status = 200, description = "Export XLSX ou PDF"))
)]
pub async fn export_stock(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<StockExportParams>,
) -> AppResult<impl IntoResponse> {
    svc_export::stock(&state, &auth, depot_id, p)
        .await
        .map(attachment)
}
