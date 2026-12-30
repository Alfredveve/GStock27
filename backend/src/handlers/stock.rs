use axum::{
    Json,
    extract::{Path, State},
};
use serde_json::Value;
use uuid::Uuid;

use crate::{
    dto::{
        common::Page,
        stock::{
            ActivityParams, AdjustmentRequest, DepotStockTotalView, MovementListParams,
            ProductTotalView, ReplenishmentParams, ReplenishmentReport, StockListParams, StockView,
            ThresholdRequest, TotalsParams,
        },
    },
    errors::AppResult,
    extract::{AppJson, AppQuery},
    middleware::auth::AuthUser,
    models::stock::{ActivityMovement, Movement},
    services::stock_service as svc,
    state::AppState,
};

/// GET /api/v1/depots/{depot_id}/stock?product_id&low_only&limit&offset
#[utoipa::path(
    get, path = "/depots/{depot_id}/stock", tag = "stock", params(("depot_id" = Uuid, Path), StockListParams),
    responses((status = 200, description = "Niveaux de stock"))
)]
pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<StockListParams>,
) -> AppResult<Json<Page<StockView>>> {
    svc::list(&state, &auth, depot_id, p).await.map(Json)
}

/// GET /api/v1/depots/{depot_id}/stock/replenishment?product_id&horizon_days
#[utoipa::path(
    get, path = "/depots/{depot_id}/stock/replenishment", tag = "stock",
    params(("depot_id" = Uuid, Path), ReplenishmentParams),
    responses((status = 200, description = "Prévision de réapprovisionnement (ventes des 90 derniers jours)"),
              (status = 400, description = "Horizon hors 1 à 365 jours"))
)]
pub async fn replenishment(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<ReplenishmentParams>,
) -> AppResult<Json<ReplenishmentReport>> {
    svc::replenishment(&state, &auth, depot_id, p)
        .await
        .map(Json)
}

/// GET /api/v1/depots/{depot_id}/stock/movements?product_id&limit&offset
#[utoipa::path(
    get, path = "/depots/{depot_id}/stock/movements", tag = "stock", params(("depot_id" = Uuid, Path), MovementListParams),
    responses((status = 200, description = "Mouvements de stock"))
)]
pub async fn movements(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<MovementListParams>,
) -> AppResult<Json<Page<Movement>>> {
    svc::movements(&state, &auth, depot_id, p).await.map(Json)
}

/// GET /api/v1/stock/activity?limit — derniers mouvements de tous les dépôts accessibles.
#[utoipa::path(
    get, path = "/stock/activity", tag = "stock", params(ActivityParams),
    responses((status = 200, description = "Mouvements récents, avec code et nom du dépôt"))
)]
pub async fn activity(
    State(state): State<AppState>,
    auth: AuthUser,
    AppQuery(p): AppQuery<ActivityParams>,
) -> AppResult<Json<Page<ActivityMovement>>> {
    svc::activity(&state, &auth, p).await.map(Json)
}

/// GET /api/v1/stock/depots — valeur et alertes par dépôt accessible (tous produits).
#[utoipa::path(
    get, path = "/stock/depots", tag = "stock",
    responses((status = 200, description = "Synthèse de stock par dépôt accessible"))
)]
pub async fn depot_totals(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Vec<DepotStockTotalView>>> {
    svc::depot_summaries(&state, &auth).await.map(Json)
}

/// GET /api/v1/stock/totals?search&limit&offset — total par produit sur les dépôts accessibles.
#[utoipa::path(
    get, path = "/stock/totals", tag = "stock", params(TotalsParams),
    responses((status = 200, description = "Totaux par produit, avec détail par dépôt"))
)]
pub async fn totals(
    State(state): State<AppState>,
    auth: AuthUser,
    AppQuery(p): AppQuery<TotalsParams>,
) -> AppResult<Json<Page<ProductTotalView>>> {
    svc::totals(&state, &auth, p).await.map(Json)
}

/// POST /api/v1/depots/{depot_id}/stock/adjustments — Admin/Superuser, idempotent.
#[utoipa::path(
    post, path = "/depots/{depot_id}/stock/adjustments", tag = "stock", params(("depot_id" = Uuid, Path)), request_body = AdjustmentRequest,
    responses((status = 200, description = "Ajustement appliqué (ou rejeu idempotent)"), (status = 400, description = "Stock insuffisant ou saisie invalide"))
)]
pub async fn adjust(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppJson(req): AppJson<AdjustmentRequest>,
) -> AppResult<Json<Value>> {
    svc::adjust(&state, &auth, depot_id, req).await.map(Json)
}

/// PUT /api/v1/depots/{depot_id}/stock/{product_id}/threshold — Admin/Superuser.
#[utoipa::path(
    put, path = "/depots/{depot_id}/stock/{product_id}/threshold", tag = "stock", params(("depot_id" = Uuid, Path), ("product_id" = Uuid, Path)), request_body = ThresholdRequest,
    responses((status = 200, description = "Seuil enregistré"))
)]
pub async fn set_threshold(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((depot_id, product_id)): Path<(Uuid, Uuid)>,
    AppJson(req): AppJson<ThresholdRequest>,
) -> AppResult<Json<StockView>> {
    svc::set_threshold(&state, &auth, depot_id, product_id, req)
        .await
        .map(Json)
}
