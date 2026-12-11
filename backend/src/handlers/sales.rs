use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde_json::Value;
use uuid::Uuid;

use crate::{
    dto::{
        common::Page,
        sale::{CancelSale, CreateSale, SaleListParams, SaleResponse},
    },
    errors::AppResult,
    extract::{AppJson, AppQuery},
    middleware::auth::AuthUser,
    models::sale::SaleSummary,
    services::sale_service as svc,
    state::AppState,
};

/// POST /api/v1/depots/{depot_id}/sales — vente POS. 201 à la création, 200 au rejeu idempotent.
#[utoipa::path(
    post, path = "/depots/{depot_id}/sales", tag = "sales", params(("depot_id" = Uuid, Path)), request_body = CreateSale,
    responses((status = 201, description = "Vente enregistrée"), (status = 200, description = "Rejeu idempotent"), (status = 400, description = "Stock, crédit ou caisse insuffisant"))
)]
pub async fn create(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppJson(req): AppJson<CreateSale>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let (created, body) = svc::create(&state, &auth, depot_id, req).await?;
    let status = if created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(body)))
}

/// GET /api/v1/depots/{depot_id}/sales?from&to&seller_id&status&q&limit&offset
#[utoipa::path(
    get, path = "/depots/{depot_id}/sales", tag = "sales", params(("depot_id" = Uuid, Path), SaleListParams),
    responses((status = 200, description = "Historique des ventes"))
)]
pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<SaleListParams>,
) -> AppResult<Json<Page<SaleSummary>>> {
    svc::list(&state, &auth, depot_id, p).await.map(Json)
}

/// POST /api/v1/sales/{sale_id}/cancel — Admin/Superuser, motif obligatoire, audité.
#[utoipa::path(
    post, path = "/sales/{sale_id}/cancel", tag = "sales", params(("sale_id" = Uuid, Path)), request_body = CancelSale,
    responses((status = 200, description = "Vente annulée"), (status = 409, description = "Déjà annulée, facturée ou avec retours"))
)]
pub async fn cancel(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<CancelSale>,
) -> AppResult<Json<SaleResponse>> {
    svc::cancel(&state, &auth, id, req).await.map(Json)
}

/// GET /api/v1/sales/{sale_id}
#[utoipa::path(
    get, path = "/sales/{sale_id}", tag = "sales", params(("sale_id" = Uuid, Path)),
    responses((status = 200, description = "Vente"), (status = 404, description = "Introuvable"))
)]
pub async fn get(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<SaleResponse>> {
    svc::get(&state, &auth, id).await.map(Json)
}
