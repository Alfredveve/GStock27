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

/// POST /api/v1/depots/{depot_id}/quotes — 201 à la création, 200 au rejeu idempotent.
#[utoipa::path(
    post, path = "/depots/{depot_id}/quotes", tag = "quotes", params(("depot_id" = Uuid, Path)), request_body = CreateQuote,
    responses((status = 201, description = "Devis émis"), (status = 200, description = "Rejeu idempotent"))
)]
pub async fn create(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppJson(req): AppJson<CreateQuote>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let (c, body) = svc::create(&state, &auth, depot_id, req).await?;
    Ok(created(c, body))
}

/// GET /api/v1/depots/{depot_id}/quotes?status&customer_id&q&from&to&limit&offset
#[utoipa::path(
    get, path = "/depots/{depot_id}/quotes", tag = "quotes", params(("depot_id" = Uuid, Path), QuoteListParams),
    responses((status = 200, description = "Devis"))
)]
pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<QuoteListParams>,
) -> AppResult<Json<Page<Quote>>> {
    svc::list(&state, &auth, depot_id, p).await.map(Json)
}

/// GET /api/v1/quotes/{quote_id}
#[utoipa::path(
    get, path = "/quotes/{quote_id}", tag = "quotes", params(("quote_id" = Uuid, Path)),
    responses((status = 200, description = "Devis"), (status = 404, description = "Introuvable"))
)]
pub async fn get(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<QuoteResponse>> {
    svc::get(&state, &auth, id).await.map(Json)
}

/// POST /api/v1/quotes/{quote_id}/cancel — auteur ou Admin/Superuser, motif, audité.
#[utoipa::path(
    post, path = "/quotes/{quote_id}/cancel", tag = "quotes", params(("quote_id" = Uuid, Path)), request_body = CancelQuote,
    responses((status = 200, description = "Devis annulé"), (status = 409, description = "Devis non ouvert"))
)]
pub async fn cancel(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<CancelQuote>,
) -> AppResult<Json<QuoteResponse>> {
    svc::cancel(&state, &auth, id, req).await.map(Json)
}

/// POST /api/v1/quotes/{quote_id}/convert — vente aux prix du devis (réponse = vente).
#[utoipa::path(
    post, path = "/quotes/{quote_id}/convert", tag = "quotes", params(("quote_id" = Uuid, Path)), request_body = ConvertQuote,
    responses((status = 201, description = "Vente créée"), (status = 200, description = "Rejeu idempotent"), (status = 409, description = "Devis expiré ou non ouvert"))
)]
pub async fn convert(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    AppJson(req): AppJson<ConvertQuote>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let (c, body) = svc::convert(&state, &auth, id, req).await?;
    Ok(created(c, body))
}
