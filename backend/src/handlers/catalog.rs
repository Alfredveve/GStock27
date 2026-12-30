use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    dto::{
        catalog::{
            CreateCategory, CreatePackaging, CreateProduct, ProductListParams, ProductResponse,
            UpdateCategory, UpdatePackaging, UpdateProduct,
        },
        common::{ListParams, Page},
    },
    errors::AppResult,
    extract::{AppJson, AppQuery},
    middleware::auth::AuthUser,
    models::catalog::{Category, Packaging},
    services::catalog_service as svc,
    state::AppState,
};

/// GET /api/v1/categories
#[utoipa::path(
    get, path = "/categories", tag = "catalog", params(ListParams),
    responses((status = 200, description = "Catégories"))
)]
pub async fn list_categories(
    State(state): State<AppState>,
    _auth: AuthUser,
    AppQuery(p): AppQuery<ListParams>,
) -> AppResult<Json<Page<Category>>> {
    svc::list_categories(&state, p).await.map(Json)
}

/// POST /api/v1/categories — Admin/Superuser.
#[utoipa::path(
    post, path = "/categories", tag = "catalog", request_body = CreateCategory,
    responses((status = 201, description = "Catégorie créée"), (status = 409, description = "Nom déjà pris"))
)]
pub async fn create_category(
    State(state): State<AppState>,
    auth: AuthUser,
    AppJson(req): AppJson<CreateCategory>,
) -> AppResult<(StatusCode, Json<Category>)> {
    Ok((
        StatusCode::CREATED,
        Json(svc::create_category(&state, &auth, req).await?),
    ))
}

/// PATCH /api/v1/categories/{category_id} — Admin/Superuser.
#[utoipa::path(
    patch, path = "/categories/{category_id}", tag = "catalog", params(("category_id" = Uuid, Path)), request_body = UpdateCategory,
    responses((status = 200, description = "Catégorie modifiée"), (status = 404, description = "Introuvable"))
)]
pub async fn update_category(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<UpdateCategory>,
) -> AppResult<Json<Category>> {
    svc::update_category(&state, &auth, id, req).await.map(Json)
}

/// DELETE /api/v1/categories/{category_id} — Admin/Superuser, si aucun produit ne l'utilise.
#[utoipa::path(
    delete, path = "/categories/{category_id}", tag = "catalog", params(("category_id" = Uuid, Path)),
    responses(
        (status = 204, description = "Catégorie supprimée"),
        (status = 404, description = "Introuvable"),
        (status = 409, description = "Catégorie utilisée par des produits")
    )
)]
pub async fn delete_category(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<StatusCode> {
    svc::delete_category(&state, &auth, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// GET /api/v1/products?search&category_id&active&updated_since&limit&offset
#[utoipa::path(
    get, path = "/products", tag = "catalog", params(ProductListParams),
    responses((status = 200, description = "Produits"))
)]
pub async fn list_products(
    State(state): State<AppState>,
    _auth: AuthUser,
    AppQuery(p): AppQuery<ProductListParams>,
) -> AppResult<Json<Page<ProductResponse>>> {
    svc::list_products(&state, p).await.map(Json)
}

/// GET /api/v1/products/{product_id}
#[utoipa::path(
    get, path = "/products/{product_id}", tag = "catalog", params(("product_id" = Uuid, Path)),
    responses((status = 200, description = "Produit et conditionnements"), (status = 404, description = "Introuvable"))
)]
pub async fn get_product(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ProductResponse>> {
    svc::get_product(&state, id).await.map(Json)
}

/// POST /api/v1/products — Admin/Superuser.
#[utoipa::path(
    post, path = "/products", tag = "catalog", request_body = CreateProduct,
    responses((status = 201, description = "Produit créé"), (status = 409, description = "SKU déjà pris"))
)]
pub async fn create_product(
    State(state): State<AppState>,
    auth: AuthUser,
    AppJson(req): AppJson<CreateProduct>,
) -> AppResult<(StatusCode, Json<ProductResponse>)> {
    Ok((
        StatusCode::CREATED,
        Json(svc::create_product(&state, &auth, req).await?),
    ))
}

/// PATCH /api/v1/products/{product_id} — Admin/Superuser.
#[utoipa::path(
    patch, path = "/products/{product_id}", tag = "catalog", params(("product_id" = Uuid, Path)), request_body = UpdateProduct,
    responses((status = 200, description = "Produit modifié"), (status = 404, description = "Introuvable"))
)]
pub async fn update_product(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<UpdateProduct>,
) -> AppResult<Json<ProductResponse>> {
    svc::update_product(&state, &auth, id, req).await.map(Json)
}

/// POST /api/v1/products/{product_id}/packagings — Admin/Superuser.
#[utoipa::path(
    post, path = "/products/{product_id}/packagings", tag = "catalog", params(("product_id" = Uuid, Path)), request_body = CreatePackaging,
    responses((status = 201, description = "Conditionnement ajouté"))
)]
pub async fn add_packaging(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<CreatePackaging>,
) -> AppResult<(StatusCode, Json<Packaging>)> {
    Ok((
        StatusCode::CREATED,
        Json(svc::add_packaging(&state, &auth, id, req).await?),
    ))
}

/// PATCH /api/v1/products/{product_id}/packagings/{packaging_id} — Admin/Superuser.
#[utoipa::path(
    patch, path = "/products/{product_id}/packagings/{packaging_id}", tag = "catalog", params(("product_id" = Uuid, Path), ("packaging_id" = Uuid, Path)), request_body = UpdatePackaging,
    responses((status = 200, description = "Conditionnement modifié"), (status = 404, description = "Introuvable"))
)]
pub async fn update_packaging(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((id, packaging_id)): Path<(Uuid, Uuid)>,
    AppJson(req): AppJson<UpdatePackaging>,
) -> AppResult<Json<Packaging>> {
    svc::update_packaging(&state, &auth, id, packaging_id, req)
        .await
        .map(Json)
}
