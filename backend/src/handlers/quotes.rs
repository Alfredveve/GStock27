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
        quote::{CancelQuote, ConvertQuote, CreateQuote, QuoteListParams, QuoteResponse},
    },
    errors::AppResult,
    extract::{AppJson, AppQuery},
    middleware::auth::AuthUser,
    models::quote::Quote,
    services::quote_service as svc,
    state::AppState,
};

fn created(created: bool, body: Value) -> (StatusCode, Json<Value>) {
    let status = if created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    (status, Json(body))
}

/// POST /api/v1/depots/{id}/quotes — 201 à la création, 200 au rejeu idempotent.
pub async fn create(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppJson(req): AppJson<CreateQuote>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let (c, body) = svc::create(&state, &auth, depot_id, req).await?;
    Ok(created(c, body))
}

/// GET /api/v1/depots/{id}/quotes?status&customer_id&q&from&to&limit&offset
pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<QuoteListParams>,
) -> AppResult<Json<Page<Quote>>> {
    svc::list(&state, &auth, depot_id, p).await.map(Json)
}

/// GET /api/v1/quotes/{id}
pub async fn get(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<QuoteResponse>> {
    svc::get(&state, &auth, id).await.map(Json)
}

/// POST /api/v1/quotes/{id}/cancel — auteur ou Admin/Superuser, motif, audité.
pub async fn cancel(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<CancelQuote>,
) -> AppResult<Json<QuoteResponse>> {
    svc::cancel(&state, &auth, id, req).await.map(Json)
}

/// POST /api/v1/quotes/{id}/convert — vente aux prix du devis (réponse = vente).
pub async fn convert(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<ConvertQuote>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let (c, body) = svc::convert(&state, &auth, id, req).await?;
    Ok(created(c, body))
}
