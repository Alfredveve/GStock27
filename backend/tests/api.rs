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

/// PostgreSQL refuse l'octet 0x00 dans le texte : rejeté en 400 avant toute requête SQL.
#[tokio::test]
async fn nul_byte_in_json_is_400() -> TestResult {
    let req = Request::post("/api/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"username":"a\u0000b","password":"x"}"#))?;
    let (status, body) = send(req).await?;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(body["error"]["code"], "BAD_REQUEST");
    Ok(())
}

#[tokio::test]
async fn nul_byte_in_query_is_400() -> TestResult {
    use axum::extract::FromRequestParts;
    use gstock27_backend::{dto::common::ListParams, extract::AppQuery};

    let (mut parts, _) = Request::get("/x?limit=1&q=a%00b")
        .body(Body::empty())?
        .into_parts();
    let res = AppQuery::<ListParams>::from_request_parts(&mut parts, &()).await;
    assert!(res.is_err(), "NUL accepté dans la requête");
    Ok(())
}

#[tokio::test]
async fn responses_carry_nosniff_header() -> TestResult {
    let res = routes::router(unreachable_state()?)
        .oneshot(Request::get("/api/v1/nope").body(Body::empty())?)
        .await?;
    assert_eq!(
        res.headers().get(header::X_CONTENT_TYPE_OPTIONS),
        Some(&header::HeaderValue::from_static("nosniff"))
    );
    Ok(())
}

#[tokio::test]
async fn credit_offline_forbidden_is_a_typed_error() {
    use axum::response::IntoResponse;
    use gstock27_backend::errors::AppError;
    let e = AppError::CreditOfflineForbidden;
    assert_eq!(e.code(), "CREDIT_OFFLINE_FORBIDDEN");
    assert_eq!(e.public_message(), "vente à crédit impossible hors ligne");
    let res = e.into_response();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}
