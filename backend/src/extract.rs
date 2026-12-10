use axum::{
    extract::{
        FromRequest, FromRequestParts, Request,
        rejection::{JsonRejection, QueryRejection},
    },
    http::request::Parts,
};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::errors::AppError;

/// Remplace `axum::Json` en entrée : un corps invalide renvoie l'erreur JSON uniforme (400).
/// Le caractère NUL est refusé dans toute chaîne (PostgreSQL le rejette dans le texte → 500 sinon).
pub struct AppJson<T>(pub T);

impl<T, S> FromRequest<S> for AppJson<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let axum::Json(value) = axum::Json::<Value>::from_request(req, state).await?;
        if contains_nul(&value) {
            return Err(nul_rejected());
        }
        serde_path_to_error::deserialize(value)
            .map(AppJson)
            .map_err(|e| AppError::BadRequest(format!("corps JSON invalide : {e}")))
    }
}

impl From<JsonRejection> for AppError {
    fn from(rejection: JsonRejection) -> Self {
        AppError::BadRequest(format!("corps JSON invalide : {}", rejection.body_text()))
    }
}

/// Remplace `axum::extract::Query` : paramètres invalides → erreur JSON uniforme (400).
/// Le caractère NUL (`%00`) est refusé, comme dans les corps JSON.
pub struct AppQuery<T>(pub T);

impl<T, S> FromRequestParts<S> for AppQuery<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        if parts.uri.query().is_some_and(|q| q.contains("%00")) {
            return Err(nul_rejected());
        }
        let axum::extract::Query(value) =
            axum::extract::Query::<T>::from_request_parts(parts, state).await?;
        Ok(AppQuery(value))
    }
}

impl From<QueryRejection> for AppError {
    fn from(rejection: QueryRejection) -> Self {
        AppError::BadRequest(format!("paramètres invalides : {}", rejection.body_text()))
    }
}

fn nul_rejected() -> AppError {
    AppError::BadRequest("caractère NUL interdit".into())
}

fn contains_nul(v: &Value) -> bool {
    match v {
        Value::String(s) => s.contains('\0'),
        Value::Array(items) => items.iter().any(contains_nul),
        Value::Object(map) => map.iter().any(|(k, v)| k.contains('\0') || contains_nul(v)),
        _ => false,
    }
}
