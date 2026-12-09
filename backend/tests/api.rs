use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use gstock27_backend::{routes, services::jwt::JwtKeys, state::AppState};
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::postgres::PgPoolOptions;
use std::{sync::Arc, time::Duration};
use tower::ServiceExt;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// Pool paresseux vers un port fermé : aucune base requise pour ces tests.
fn unreachable_state() -> Result<AppState, Box<dyn std::error::Error>> {
    let db = PgPoolOptions::new()
        .acquire_timeout(Duration::from_millis(500))
        .connect_lazy("postgres://nobody:nopass@127.0.0.1:1/none")?;
    let jwt = Arc::new(JwtKeys::new("0123456789abcdef0123456789abcdef", 5)?);
    Ok(AppState {
        db,
        jwt,
        business_tz: "UTC".into(),
    })
}

async fn send(req: Request<Body>) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let res = routes::router(unreachable_state()?).oneshot(req).await?;
    let status = res.status();
    let bytes = res.into_body().collect().await?.to_bytes();
    Ok((status, serde_json::from_slice(&bytes)?))
}

async fn get(uri: &str) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send(Request::get(uri).body(Body::empty())?).await
}

#[tokio::test]
async fn health_returns_503_when_db_down() -> TestResult {
    let (status, body) = get("/api/v1/health").await?;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["error"]["code"], "SERVICE_UNAVAILABLE");
    Ok(())
}

#[tokio::test]
async fn unknown_route_returns_json_404() -> TestResult {
    let (status, body) = get("/api/v1/nope").await?;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "NOT_FOUND");
    Ok(())
}

#[tokio::test]
async fn me_without_token_is_401() -> TestResult {
    let (status, body) = get("/api/v1/auth/me").await?;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["error"]["code"], "UNAUTHORIZED");
    Ok(())
}

#[tokio::test]
async fn me_with_invalid_token_is_401() -> TestResult {
    let req = Request::get("/api/v1/auth/me")
        .header(header::AUTHORIZATION, "Bearer pas.un.jwt")
        .body(Body::empty())?;
    let (status, _) = send(req).await?;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    Ok(())
}
