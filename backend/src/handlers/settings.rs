use axum::{Json, extract::State};

use crate::{
    dto::settings::{Currency, SetCurrency},
    errors::AppResult,
    extract::AppJson,
    middleware::auth::AuthUser,
    services::settings_service,
    state::AppState,
};

/// GET /api/v1/settings/currency — tout utilisateur connecté.
#[utoipa::path(
    get, path = "/settings/currency", tag = "settings",
    responses((status = 200, description = "Devise de l'installation"))
)]
pub async fn currency(State(state): State<AppState>, _auth: AuthUser) -> AppResult<Json<Currency>> {
    settings_service::get(&state).await.map(Json)
}

/// PUT /api/v1/settings/currency — Admin. Aucun montant converti, audité.
#[utoipa::path(
    put, path = "/settings/currency", tag = "settings", request_body = SetCurrency,
    responses(
        (status = 200, description = "Devise modifiée"),
        (status = 400, description = "Devise invalide"),
        (status = 403, description = "Admin uniquement")
    )
)]
pub async fn set_currency(
    State(state): State<AppState>,
    auth: AuthUser,
    AppJson(req): AppJson<SetCurrency>,
) -> AppResult<Json<Currency>> {
    settings_service::set(&state, &auth, req).await.map(Json)
}
