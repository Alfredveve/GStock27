use axum::{Router, routing::get};
use tower_http::trace::TraceLayer;

use crate::{errors::AppError, handlers, state::AppState};

pub fn router(state: AppState) -> Router {
    let v1 = Router::new().route("/health", get(handlers::health::health));

    Router::new()
        .nest("/api/v1", v1)
        .fallback(|| async { AppError::NotFound("route introuvable".into()) })
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
