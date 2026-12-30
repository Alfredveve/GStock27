use axum::{Json, extract::State};

use crate::{
    dto::settings::{Currency, MarginSettings, SetCurrency, SetMarginSettings},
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

/// GET /api/v1/settings/margin — tout utilisateur connecté.
#[utoipa::path(
    get, path = "/settings/margin", tag = "settings",
    responses((status = 200, description = "Seuil de marge minimale global"))
)]
pub async fn margin(
    State(state): State<AppState>,
    _auth: AuthUser,
) -> AppResult<Json<MarginSettings>> {
    settings_service::margin(&state).await.map(Json)
}

/// PUT /api/v1/settings/margin — Admin. Seuil global en pourcentage, audité.
#[utoipa::path(
    put, path = "/settings/margin", tag = "settings", request_body = SetMarginSettings,
    responses(
        (status = 200, description = "Seuil modifié"),
        (status = 400, description = "Seuil hors de 0 à 100 % ou plus de 4 décimales"),
        (status = 403, description = "Admin uniquement")
    )
)]
pub async fn set_margin(
    State(state): State<AppState>,
    auth: AuthUser,
    AppJson(req): AppJson<SetMarginSettings>,
) -> AppResult<Json<MarginSettings>> {
    settings_service::set_margin(&state, &auth, req)
        .await
        .map(Json)
}
