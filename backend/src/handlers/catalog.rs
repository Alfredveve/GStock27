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
pub async fn list_categories(
    State(state): State<AppState>,
    _auth: AuthUser,
    AppQuery(p): AppQuery<ListParams>,
) -> AppResult<Json<Page<Category>>> {
    svc::list_categories(&state, p).await.map(Json)
}

/// POST /api/v1/categories — Admin/Superuser.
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

/// PATCH /api/v1/categories/{id} — Admin/Superuser.
pub async fn update_category(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<UpdateCategory>,
) -> AppResult<Json<Category>> {
    svc::update_category(&state, &auth, id, req).await.map(Json)
}

/// GET /api/v1/products?search&category_id&active&updated_since&limit&offset
pub async fn list_products(
    State(state): State<AppState>,
    _auth: AuthUser,
    AppQuery(p): AppQuery<ProductListParams>,
) -> AppResult<Json<Page<ProductResponse>>> {
    svc::list_products(&state, p).await.map(Json)
}

/// GET /api/v1/products/{id}
pub async fn get_product(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ProductResponse>> {
    svc::get_product(&state, id).await.map(Json)
}

/// POST /api/v1/products — Admin/Superuser.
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

/// PATCH /api/v1/products/{id} — Admin/Superuser.
pub async fn update_product(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<UpdateProduct>,
) -> AppResult<Json<ProductResponse>> {
    svc::update_product(&state, &auth, id, req).await.map(Json)
}

/// POST /api/v1/products/{id}/packagings — Admin/Superuser.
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

/// PATCH /api/v1/products/{id}/packagings/{packaging_id} — Admin/Superuser.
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
