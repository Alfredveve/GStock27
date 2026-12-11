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
        container::{
            BalancesResponse, ContainerListParams, ContainerMovementParams, ContainerOperation,
            CreateContainer, SetComposition, UpdateContainer,
        },
    },
    errors::AppResult,
    extract::{AppJson, AppQuery},
    middleware::auth::AuthUser,
    models::container::{CompositionItem, Container, ContainerMovementView},
    services::container_service as svc,
    state::AppState,
};

/// GET /api/v1/containers?include_inactive
#[utoipa::path(
    get, path = "/containers", tag = "containers", params(ContainerListParams),
    responses((status = 200, description = "Catalogue des emballages"))
)]
pub async fn list(
    State(state): State<AppState>,
    _auth: AuthUser,
    AppQuery(p): AppQuery<ContainerListParams>,
) -> AppResult<Json<Vec<Container>>> {
    svc::list(&state, p).await.map(Json)
}

/// POST /api/v1/containers — Admin/Superuser.
#[utoipa::path(
    post, path = "/containers", tag = "containers", request_body = CreateContainer,
    responses((status = 201, description = "Emballage créé"))
)]
pub async fn create(
    State(state): State<AppState>,
    auth: AuthUser,
    AppJson(req): AppJson<CreateContainer>,
) -> AppResult<(StatusCode, Json<Container>)> {
    let c = svc::create(&state, &auth, req).await?;
    Ok((StatusCode::CREATED, Json(c)))
}

/// PATCH /api/v1/containers/{container_id} — Admin/Superuser ; prix de consigne audité.
#[utoipa::path(
    patch, path = "/containers/{container_id}", tag = "containers", params(("container_id" = Uuid, Path)), request_body = UpdateContainer,
    responses((status = 200, description = "Emballage modifié"), (status = 404, description = "Introuvable"))
)]
pub async fn update(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<UpdateContainer>,
) -> AppResult<Json<Container>> {
    svc::update(&state, &auth, id, req).await.map(Json)
}

/// GET /api/v1/products/{product_id}/packagings/{packaging_id}/containers
#[utoipa::path(
    get, path = "/products/{product_id}/packagings/{packaging_id}/containers", tag = "containers", params(("product_id" = Uuid, Path), ("packaging_id" = Uuid, Path)),
    responses((status = 200, description = "Composition du conditionnement"))
)]
pub async fn get_composition(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path((product_id, packaging_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<Vec<CompositionItem>>> {
    svc::get_composition(&state, product_id, packaging_id)
        .await
        .map(Json)
}

/// PUT /api/v1/products/{product_id}/packagings/{packaging_id}/containers — Admin/Superuser.
#[utoipa::path(
    put, path = "/products/{product_id}/packagings/{packaging_id}/containers", tag = "containers", params(("product_id" = Uuid, Path), ("packaging_id" = Uuid, Path)), request_body = SetComposition,
    responses((status = 200, description = "Composition enregistrée"))
)]
pub async fn set_composition(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((product_id, packaging_id)): Path<(Uuid, Uuid)>,
    AppJson(req): AppJson<SetComposition>,
) -> AppResult<Json<Vec<CompositionItem>>> {
    svc::set_composition(&state, &auth, product_id, packaging_id, req)
        .await
        .map(Json)
}

/// GET /api/v1/depots/{depot_id}/containers — vides présents au dépôt.
#[utoipa::path(
    get, path = "/depots/{depot_id}/containers", tag = "containers", params(("depot_id" = Uuid, Path)),
    responses((status = 200, description = "Vides au dépôt"))
)]
pub async fn depot_balances(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
) -> AppResult<Json<BalancesResponse>> {
    svc::depot_balances(&state, &auth, depot_id).await.map(Json)
}

/// GET /api/v1/depots/{depot_id}/containers/movements?container_id&limit&offset
#[utoipa::path(
    get, path = "/depots/{depot_id}/containers/movements", tag = "containers", params(("depot_id" = Uuid, Path), ContainerMovementParams),
    responses((status = 200, description = "Journal des emballages"))
)]
pub async fn movements(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<ContainerMovementParams>,
) -> AppResult<Json<Page<ContainerMovementView>>> {
    svc::movements(&state, &auth, depot_id, p).await.map(Json)
}

/// POST /api/v1/depots/{depot_id}/containers/movements — opération idempotente.
#[utoipa::path(
    post, path = "/depots/{depot_id}/containers/movements", tag = "containers", params(("depot_id" = Uuid, Path)), request_body = ContainerOperation,
    responses((status = 200, description = "Opération enregistrée (ou rejeu idempotent)"), (status = 400, description = "Solde insuffisant ou saisie invalide"))
)]
pub async fn operate(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppJson(req): AppJson<ContainerOperation>,
) -> AppResult<Json<Value>> {
    svc::operate(&state, &auth, depot_id, req).await.map(Json)
}

/// GET /api/v1/customers/{customer_id}/containers — emballages détenus par le client.
#[utoipa::path(
    get, path = "/customers/{customer_id}/containers", tag = "containers", params(("customer_id" = Uuid, Path)),
    responses((status = 200, description = "Emballages détenus par le client"))
)]
pub async fn customer_balances(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<BalancesResponse>> {
    svc::customer_balances(&state, id).await.map(Json)
}

/// GET /api/v1/suppliers/{supplier_id}/containers — emballages dus au fournisseur.
#[utoipa::path(
    get, path = "/suppliers/{supplier_id}/containers", tag = "containers", params(("supplier_id" = Uuid, Path)),
    responses((status = 200, description = "Emballages dus au fournisseur"))
)]
pub async fn supplier_balances(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<BalancesResponse>> {
    svc::supplier_balances(&state, id).await.map(Json)
}
