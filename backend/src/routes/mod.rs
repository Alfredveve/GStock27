use axum::{
    Router,
    routing::{get, post, put},
};
use tower_http::trace::TraceLayer;

use crate::{errors::AppError, handlers, state::AppState};

pub fn router(state: AppState) -> Router {
    let v1 = Router::new()
        .route("/health", get(handlers::health::health))
        .route("/auth/login", post(handlers::auth::login))
        .route("/auth/me", get(handlers::auth::me))
        .route("/auth/password", post(handlers::auth::change_password))
        .route(
            "/depots",
            get(handlers::depots::list).post(handlers::depots::create),
        )
        .route(
            "/depots/{id}",
            get(handlers::depots::get).patch(handlers::depots::update),
        )
        .route(
            "/users",
            get(handlers::users::list).post(handlers::users::create),
        )
        .route(
            "/users/{id}",
            get(handlers::users::get).patch(handlers::users::update),
        )
        .route("/users/{id}/password", put(handlers::users::reset_password));

    Router::new()
        .nest("/api/v1", v1)
        .fallback(|| async { AppError::NotFound("route introuvable".into()) })
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
