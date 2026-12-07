use axum::extract::{FromRequest, rejection::JsonRejection};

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
