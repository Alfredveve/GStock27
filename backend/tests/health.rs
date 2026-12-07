use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use gstock27_backend::{routes, state::AppState};
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::postgres::PgPoolOptions;
use std::time::Duration;
use tower::ServiceExt;

/// Pool paresseux vers un port fermé : aucune base requise pour ces tests.
fn unreachable_state() -> Result<AppState, sqlx::Error> {
    let db = PgPoolOptions::new()
        .acquire_timeout(Duration::from_millis(500))
        .connect_lazy("postgres://nobody:nopass@127.0.0.1:1/none")?;
    Ok(AppState { db })
}

async fn call(uri: &str) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let app = routes::router(unreachable_state()?);
    let res = app.oneshot(Request::get(uri).body(Body::empty())?).await?;
    let status = res.status();
    let bytes = res.into_body().collect().await?.to_bytes();
    Ok((status, serde_json::from_slice(&bytes)?))
}

#[tokio::test]
async fn health_returns_503_when_db_down() -> Result<(), Box<dyn std::error::Error>> {
    let (status, body) = call("/api/v1/health").await?;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["error"]["code"], "SERVICE_UNAVAILABLE");
    Ok(())
}

#[tokio::test]
async fn unknown_route_returns_json_404() -> Result<(), Box<dyn std::error::Error>> {
    let (status, body) = call("/api/v1/nope").await?;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "NOT_FOUND");
    Ok(())
}
