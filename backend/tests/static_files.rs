//! Interface web servie par l'API (`STATIC_DIR`, production) — sans base.

use axum::{
    body::Body,
    http::{Request, StatusCode, header},
    response::Response,
};
use gstock27_backend::{routes, services::jwt::JwtKeys, state::AppState};
use http_body_util::BodyExt;
use sqlx::postgres::PgPoolOptions;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};
use tower::ServiceExt;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const INDEX: &str = "<!doctype html><title>GStock27</title>";
const SCRIPT: &str = "console.log('app')";
const SECRET: &str = "ne-doit-jamais-sortir";

/// Arborescence `<tmp>/<nom>/dist/{index.html, assets/app-abc123.js}` + un fichier hors `dist`.
fn site(name: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let root = std::env::temp_dir().join(format!("gstock27-static-{name}-{}", std::process::id()));
    let dist = root.join("dist");
    fs::create_dir_all(dist.join("assets"))?;
    fs::write(dist.join("index.html"), INDEX)?;
    fs::write(dist.join("assets").join("app-abc123.js"), SCRIPT)?;
    fs::write(root.join("secret.txt"), SECRET)?;
    Ok(dist)
}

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

async fn get(dist: &Path, uri: &str) -> Result<(Response, String), Box<dyn std::error::Error>> {
    let res = routes::router_with_static(unreachable_state()?, dist)
        .oneshot(Request::get(uri).body(Body::empty())?)
        .await?;
    let (parts, body) = res.into_parts();
    let text = String::from_utf8(body.collect().await?.to_bytes().to_vec())?;
    Ok((Response::from_parts(parts, Body::empty()), text))
}

fn header_of(res: &Response, name: header::HeaderName) -> String {
    res.headers()
        .get(name)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_string()
}

#[tokio::test]
async fn index_and_app_routes_serve_index_html() -> TestResult {
    let dist = site("index")?;
    for uri in ["/", "/sales/42", "/stock?tab=movements"] {
        let (res, body) = get(&dist, uri).await?;
        assert_eq!(res.status(), StatusCode::OK, "{uri}");
        assert_eq!(body, INDEX, "{uri}");
        assert_eq!(header_of(&res, header::CACHE_CONTROL), "no-cache", "{uri}");
        let csp = header_of(&res, header::CONTENT_SECURITY_POLICY);
        assert!(csp.contains("default-src 'self'"), "{uri}: {csp}");
        assert!(csp.contains("frame-ancestors 'none'"), "{uri}: {csp}");
        assert!(!csp.contains("unsafe-inline"), "{uri}: {csp}");
    }
    Ok(())
}

#[tokio::test]
async fn hashed_assets_are_cached_permanently() -> TestResult {
    let dist = site("assets")?;
    let (res, body) = get(&dist, "/assets/app-abc123.js").await?;
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(body, SCRIPT);
    assert!(header_of(&res, header::CACHE_CONTROL).contains("immutable"));
    Ok(())
}

#[tokio::test]
async fn api_stays_json_under_static_mode() -> TestResult {
    let dist = site("api")?;
    for uri in ["/api", "/api/nope", "/api/v1/nope"] {
        let (res, body) = get(&dist, uri).await?;
        assert_eq!(res.status(), StatusCode::NOT_FOUND, "{uri}");
        let json: serde_json::Value = serde_json::from_str(&body)?;
        assert_eq!(json["error"]["code"], "NOT_FOUND", "{uri}");
    }
    let (res, body) = get(&dist, "/api/v1/auth/me").await?;
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    assert!(body.contains("UNAUTHORIZED"));
    assert_eq!(header_of(&res, header::X_CONTENT_TYPE_OPTIONS), "nosniff");
    Ok(())
}

#[tokio::test]
async fn files_outside_static_dir_are_never_served() -> TestResult {
    let dist = site("traversal")?;
    for uri in [
        "/../secret.txt",
        "/%2e%2e/secret.txt",
        "/assets/..%2f..%2fsecret.txt",
    ] {
        let (_, body) = get(&dist, uri).await?;
        assert!(
            !body.contains(SECRET),
            "{uri} a exposé un fichier hors du dossier"
        );
    }
    Ok(())
}
