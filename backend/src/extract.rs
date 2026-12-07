use axum::extract::{
    FromRequest, FromRequestParts,
    rejection::{JsonRejection, QueryRejection},
};

use crate::errors::AppError;

/// Remplace `axum::Json` en entrée : un corps invalide renvoie l'erreur JSON uniforme (400).
#[derive(FromRequest)]
#[from_request(via(axum::Json), rejection(AppError))]
pub struct AppJson<T>(pub T);

impl From<JsonRejection> for AppError {
    fn from(rejection: JsonRejection) -> Self {
        AppError::BadRequest(format!("corps JSON invalide : {}", rejection.body_text()))
    }
}

/// Remplace `axum::extract::Query` : paramètres invalides → erreur JSON uniforme (400).
#[derive(FromRequestParts)]
#[from_request(via(axum::extract::Query), rejection(AppError))]
pub struct AppQuery<T>(pub T);

impl From<QueryRejection> for AppError {
    fn from(rejection: QueryRejection) -> Self {
        AppError::BadRequest(format!("paramètres invalides : {}", rejection.body_text()))
    }
}
