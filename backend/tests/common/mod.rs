//! Contexte partagé des tests sur base réelle (`#[sqlx::test]`).
#![allow(dead_code)]
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use gstock27_backend::{
    models::user::Role,
    repositories::user_repo,
    routes,
    services::{jwt::JwtKeys, password},
    state::AppState,
};
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::PgPool;
use std::sync::Arc;
use tower::ServiceExt;
use uuid::Uuid;

pub type R<T = ()> = Result<T, Box<dyn std::error::Error>>;

/// Client « passager » de test (nom et téléphone obligatoires, règle de traçabilité des ventes).
/// Créé par `walk_in` dans chaque base de test qui enregistre des ventes.
pub const WALK_IN: &str = "00000000-0000-4000-8000-00000000c0de";

/// Insère le client passager `WALK_IN` (idempotent).
pub async fn walk_in(db: &sqlx::PgPool) -> R {
    sqlx::query(
        "INSERT INTO customers (id, code, name, phone) \
         VALUES ('00000000-0000-4000-8000-00000000c0de', 'PASSAGER', 'Passager', '0600000000') \
         ON CONFLICT (id) DO NOTHING",
    )
    .execute(db)
    .await?;
    Ok(())
}

pub struct Ctx {
    pub app: Router,
    pub jwt: Arc<JwtKeys>,
    pub db: PgPool,
}

impl Ctx {
    pub fn new(db: PgPool) -> R<Self> {
        let jwt = Arc::new(JwtKeys::new("0123456789abcdef0123456789abcdef", 5)?);
        let app = routes::router(AppState {
            db: db.clone(),
            jwt: jwt.clone(),
            business_tz: "UTC".into(),
        });
        Ok(Self { app, jwt, db })
    }

    /// Crée un utilisateur en base et renvoie (id, jeton).
    pub async fn user(&self, username: &str, role: Role) -> R<(Uuid, String)> {
        let hash = password::hash("motdepasse1".into()).await?;
        let mut conn = self.db.acquire().await?;
        let id = user_repo::insert(&mut conn, username, username, &hash, role).await?;
        Ok((id, self.jwt.issue(id)?))
    }

    pub async fn call(
        &self,
        method: Method,
        uri: &str,
        token: &str,
        body: Option<Value>,
    ) -> R<(StatusCode, Value)> {
        let mut req = Request::builder()
            .method(method)
            .uri(format!("/api/v1{uri}"))
            .header(header::AUTHORIZATION, format!("Bearer {token}"));
        let body = match body {
            Some(b) => {
                req = req.header(header::CONTENT_TYPE, "application/json");
                Body::from(serde_json::to_vec(&b)?)
            }
            None => Body::empty(),
        };
        let res = self.app.clone().oneshot(req.body(body)?).await?;
        let status = res.status();
        let bytes = res.into_body().collect().await?.to_bytes();
        let json = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes)?
        };
        Ok((status, json))
    }

    /// GET brut : statut, en-têtes et corps binaire (exports).
    pub async fn raw(
        &self,
        uri: &str,
        token: &str,
    ) -> R<(StatusCode, axum::http::HeaderMap, Vec<u8>)> {
        let req = Request::builder()
            .method(Method::GET)
            .uri(format!("/api/v1{uri}"))
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .body(Body::empty())?;
        let res = self.app.clone().oneshot(req).await?;
        let (status, headers) = (res.status(), res.headers().clone());
        let bytes = res.into_body().collect().await?.to_bytes().to_vec();
        Ok((status, headers, bytes))
    }

    /// GET brut avec un en-tête supplémentaire (ex. `If-None-Match`).
    pub async fn raw_with(
        &self,
        uri: &str,
        token: &str,
        header: (&str, &str),
    ) -> R<(StatusCode, axum::http::HeaderMap, Vec<u8>)> {
        let req = Request::builder()
            .method(Method::GET)
            .uri(format!("/api/v1{uri}"))
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .header(header.0, header.1)
            .body(Body::empty())?;
        let res = self.app.clone().oneshot(req).await?;
        let (status, headers) = (res.status(), res.headers().clone());
        let bytes = res.into_body().collect().await?.to_bytes().to_vec();
        Ok((status, headers, bytes))
    }

    /// POST d'un corps brut (fichier importé) ; corps de réponse non JSON rendu en chaîne.
    pub async fn upload(
        &self,
        uri: &str,
        token: &str,
        content_type: &str,
        body: Vec<u8>,
    ) -> R<(StatusCode, Value)> {
        let req = Request::builder()
            .method(Method::POST)
            .uri(format!("/api/v1{uri}"))
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .header(header::CONTENT_TYPE, content_type)
            .body(Body::from(body))?;
        let res = self.app.clone().oneshot(req).await?;
        let status = res.status();
        let bytes = res.into_body().collect().await?.to_bytes();
        let json = serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()));
        Ok((status, json))
    }

    pub async fn audit_actions(&self) -> R<Vec<String>> {
        Ok(
            sqlx::query_scalar("SELECT action FROM audit_logs ORDER BY id")
                .fetch_all(&self.db)
                .await?,
        )
    }
}

impl Ctx {
    /// Alimente le coffre d'un dépôt (ajustement direct en base, hors API).
    pub async fn fund_safe(&self, depot: Uuid, amount: &str) -> R {
        if amount.trim_start_matches('0').is_empty() {
            return Ok(());
        }
        let admin: Uuid = sqlx::query_scalar("SELECT id FROM users ORDER BY created_at LIMIT 1")
            .fetch_one(&self.db)
            .await?;
        sqlx::query(
            "WITH a AS (UPDATE treasury_accounts SET balance = balance + $2::numeric                         WHERE kind = 'safe' AND depot_id = $1 RETURNING id, balance)              INSERT INTO treasury_movements (account_id, movement_type, amount, balance_after, user_id, reason)              SELECT id, 'adjustment', $2::numeric, balance, $3, 'test' FROM a",
        )
        .bind(depot)
        .bind(amount)
        .bind(admin)
        .execute(&self.db)
        .await?;
        Ok(())
    }
}

pub fn id_of(v: &Value) -> R<Uuid> {
    Ok(v["id"].as_str().ok_or("id manquant")?.parse()?)
}

/// Texte brut d'un PDF : flux décompressés (Flate) puis concaténés, pour chercher une mention.
pub fn pdf_text(pdf: &[u8]) -> String {
    use std::io::Read;
    let mut out = String::new();
    let mut rest = pdf;
    while let Some(start) = find(rest, b"stream") {
        let mut body = &rest[start + 6..];
        body = body.strip_prefix(b"\r").unwrap_or(body);
        body = body.strip_prefix(b"\n").unwrap_or(body);
        let Some(end) = find(body, b"endstream") else {
            break;
        };
        let mut text = Vec::new();
        let raw = if flate2::read::ZlibDecoder::new(&body[..end])
            .read_to_end(&mut text)
            .is_ok()
        {
            String::from_utf8_lossy(&text).into_owned()
        } else {
            String::from_utf8_lossy(&body[..end]).into_owned()
        };
        // Opérateurs texte : `(littéral) Tj` tel quel, `<hex> Tj` (caractères accentués,
        // WinAnsi) décodé octet par octet.
        for line in raw.lines() {
            let op = line.trim_end_matches("Tj").trim();
            if let Some(hex) = op.strip_prefix('<').and_then(|h| h.strip_suffix('>')) {
                let bytes: Vec<u8> = (0..hex.len() / 2)
                    .filter_map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok())
                    .collect();
                out.extend(bytes.iter().map(|&b| char::from(b)));
            } else {
                out.push_str(line);
            }
            out.push('\n');
        }
        rest = &body[end + 9..];
    }
    out
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}
