use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};
use uuid::Uuid;

use crate::{
    dto::{
        common::Page,
        invoice::{InvoiceListParams, InvoiceResponse, IssueInvoice},
    },
    errors::AppResult,
    extract::{AppJson, AppQuery},
    handlers::reports::attachment,
    middleware::auth::AuthUser,
    models::invoice::Invoice,
    services::invoice_service as svc,
    state::AppState,
};

/// POST /api/v1/sales/{sale_id}/invoice — 201 à l'émission, 200 si déjà émise (même facture).
#[utoipa::path(
    post, path = "/sales/{sale_id}/invoice", tag = "invoices", params(("sale_id" = Uuid, Path)), request_body = IssueInvoice,
    responses((status = 201, description = "Facture émise"), (status = 200, description = "Facture déjà émise"), (status = 409, description = "Vente non facturable"))
)]
pub async fn issue(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(sale_id): Path<Uuid>,
    AppJson(req): AppJson<IssueInvoice>,
) -> AppResult<(StatusCode, Json<InvoiceResponse>)> {
    let (created, body) = svc::issue(&state, &auth, sale_id, req).await?;
    let status = if created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(body)))
}

/// GET /api/v1/depots/{depot_id}/invoices?q&customer_id&from&to&limit&offset
#[utoipa::path(
    get, path = "/depots/{depot_id}/invoices", tag = "invoices", params(("depot_id" = Uuid, Path), InvoiceListParams),
    responses((status = 200, description = "Factures"))
)]
pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<InvoiceListParams>,
) -> AppResult<Json<Page<Invoice>>> {
    svc::list(&state, &auth, depot_id, p).await.map(Json)
}

/// GET /api/v1/invoices/{invoice_id}
#[utoipa::path(
    get, path = "/invoices/{invoice_id}", tag = "invoices", params(("invoice_id" = Uuid, Path)),
    responses((status = 200, description = "Facture"), (status = 404, description = "Introuvable"))
)]
pub async fn get(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<InvoiceResponse>> {
    svc::get(&state, &auth, id).await.map(Json)
}

/// GET /api/v1/invoices/{invoice_id}/pdf — pièce jointe A4.
#[utoipa::path(
    get, path = "/invoices/{invoice_id}/pdf", tag = "invoices", params(("invoice_id" = Uuid, Path)),
    responses((status = 200, description = "PDF de la facture", content_type = "application/pdf"), (status = 404, description = "Introuvable"))
)]
pub async fn pdf(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    svc::pdf(&state, &auth, id).await.map(attachment)
}
