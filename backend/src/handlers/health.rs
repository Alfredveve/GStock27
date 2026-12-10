use axum::{Json, extract::State};
use serde_json::{Value, json};

use crate::{
    errors::{AppError, AppResult},
    state::AppState,
};

/// GET /api/v1/health — vérifie l'API et la connexion PostgreSQL.
#[utoipa::path(
    get, path = "/health", tag = "system", security(()),
    responses((status = 200, description = "API et base disponibles"), (status = 503, description = "Base indisponible"))
)]
pub async fn health(State(state): State<AppState>) -> AppResult<Json<Value>> {
    sqlx::query("SELECT 1")
        .execute(&state.db)
        .await
        .map_err(|e| {
            tracing::warn!(error = %e, "health: base indisponible");
            AppError::ServiceUnavailable("base de données indisponible".into())
        })?;
    Ok(Json(json!({ "status": "ok", "database": "ok" })))
}
