use axum::{
    Json,
    extract::{Path, State},
    response::IntoResponse,
};
use uuid::Uuid;

use crate::{
    dto::{
        common::Page,
        credit_note::{CreditNoteListParams, CreditNoteResponse},
    },
    errors::AppResult,
    extract::AppQuery,
    handlers::reports::attachment,
    middleware::auth::AuthUser,
    models::credit_note::CreditNote,
    services::credit_note_service as svc,
    state::AppState,
};

/// GET /api/v1/depots/{id}/credit-notes?q&customer_id&from&to&limit&offset
pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(depot_id): Path<Uuid>,
    AppQuery(p): AppQuery<CreditNoteListParams>,
) -> AppResult<Json<Page<CreditNote>>> {
    svc::list(&state, &auth, depot_id, p).await.map(Json)
}

/// GET /api/v1/credit-notes/{id}
pub async fn get(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<CreditNoteResponse>> {
    svc::get(&state, &auth, id).await.map(Json)
}

/// GET /api/v1/credit-notes/{id}/pdf — pièce jointe A4.
pub async fn pdf(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    svc::pdf(&state, &auth, id).await.map(attachment)
}
