use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

/// Erreur applicative unique, convertie en réponse JSON uniforme :
/// `{ "error": { "code": "...", "message": "..." } }`
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{0}")]
    BadRequest(String),
    /// Stock global insuffisant (déconditionnement compris) : HTTP 400.
    #[error("{0}")]
    InsufficientStock(String),
    /// Opération en espèces sans session de caisse ouverte : HTTP 400.
    #[error("aucune session de caisse ouverte pour cet utilisateur dans ce dépôt")]
    CashSessionRequired,
    /// Coffre du dépôt insuffisant (fond de caisse, apport, dépense, versement) : HTTP 400.
    #[error("{0}")]
    SafeInsufficient(String),
    /// Prix envoyé par une caisse hors ligne ni actuel ni récent : HTTP 400.
    #[error("{0}")]
    PriceUnknown(String),
    /// Vente hors ligne payée (en partie) à crédit, refusée définitivement : HTTP 400.
    #[error("vente à crédit impossible hors ligne")]
    CreditOfflineForbidden,
    /// Encours client dépassé (vente à crédit) : HTTP 400.
    #[error("{0}")]
    CreditLimitExceeded(String),
    /// Toute vente exige un client identifié (traçabilité) : HTTP 400.
    #[error(
        "client obligatoire pour toute vente : sélectionnez ou créez un client (nom et téléphone)"
    )]
    CustomerRequired,
    /// Client sans téléphone (pièce justificative absente) : HTTP 400.
    #[error("{0}")]
    CustomerPhoneRequired(String),
    /// Client de passage sans téléphone valide (6 à 15 chiffres) : HTTP 400.
    #[error("walk_in.phone : 6 à 15 chiffres requis")]
    WalkInPhoneRequired,
    /// Vente à perte (prix catalogue sous le CUMP) sans dérogation Admin : HTTP 400.
    #[error("{0}")]
    SaleAtLoss(String),
    /// Prix catalogue modifié sous le seuil de marge sans motif Admin : HTTP 400.
    #[error("{0}")]
    MarginBelowThreshold(String),
    /// Vente qui ferait descendre le stock sous le seuil du produit (réserve, Admin compris) : HTTP 400.
    #[error("{0}")]
    BelowThreshold(String),
    #[error("authentification requise")]
    Unauthorized,
    #[error("identifiants invalides")]
    InvalidCredentials,
    #[error("accès refusé")]
    Forbidden,
    /// Inscription non encore activée par un Admin (mot de passe correct) : HTTP 403.
    #[error("compte en attente d'activation par un administrateur")]
    AccountPending,
    /// Mot de passe temporaire : seul son changement est autorisé : HTTP 403.
    #[error("changez votre mot de passe temporaire pour continuer")]
    PasswordChangeRequired,
    /// Solde d'ouverture refusé : déjà repris ou compte déjà mouvementé : HTTP 409.
    #[error("{0}")]
    OpeningAlreadySet(String),
    /// Format de fichier refusé (import) : HTTP 415.
    #[error("{0}")]
    UnsupportedFormat(String),
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    Conflict(String),
    #[error("{0}")]
    ServiceUnavailable(String),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    #[error("{0}")]
    Internal(String),
}

/// Violations de contraintes PostgreSQL traduites en erreurs client (message générique).
fn pg_constraint(e: &sqlx::Error) -> Option<(StatusCode, &'static str, &'static str)> {
    let code = e.as_database_error()?.code()?;
    match code.as_ref() {
        "23505" => Some((StatusCode::CONFLICT, "CONFLICT", "valeur déjà utilisée")),
        "23503" => Some((
            StatusCode::BAD_REQUEST,
            "BAD_REQUEST",
            "référence invalide ou encore utilisée",
        )),
        "23514" | "23502" => Some((StatusCode::BAD_REQUEST, "BAD_REQUEST", "donnée invalide")),
        _ => None,
    }
}

impl AppError {
    /// Code d'erreur public (ex. `INSUFFICIENT_STOCK`), identique à la réponse HTTP.
    pub fn code(&self) -> &'static str {
        self.status_and_code().1
    }

    /// Message public : jamais le détail d'une erreur interne/SQL.
    pub fn public_message(&self) -> String {
        match self {
            Self::Database(sqlx::Error::RowNotFound) => "ressource introuvable".to_string(),
            Self::Database(e) if pg_constraint(e).is_some() => pg_constraint(e)
                .map(|(_, _, m)| m.to_string())
                .unwrap_or_default(),
            Self::Database(e) => {
                tracing::error!(error = %e, "erreur base de données");
                "erreur interne".to_string()
            }
            Self::Internal(e) => {
                tracing::error!(error = %e, "erreur interne");
                "erreur interne".to_string()
            }
            other => other.to_string(),
        }
    }

    fn status_and_code(&self) -> (StatusCode, &'static str) {
        if let Self::Database(e) = self
            && let Some((status, code, _)) = pg_constraint(e)
        {
            return (status, code);
        }
        match self {
            Self::BadRequest(_) => (StatusCode::BAD_REQUEST, "BAD_REQUEST"),
            Self::InsufficientStock(_) => (StatusCode::BAD_REQUEST, "INSUFFICIENT_STOCK"),
            Self::CashSessionRequired => (StatusCode::BAD_REQUEST, "CASH_SESSION_REQUIRED"),
            Self::CreditLimitExceeded(_) => (StatusCode::BAD_REQUEST, "CREDIT_LIMIT_EXCEEDED"),
            Self::CustomerRequired => (StatusCode::BAD_REQUEST, "CUSTOMER_REQUIRED"),
            Self::CustomerPhoneRequired(_) => (StatusCode::BAD_REQUEST, "CUSTOMER_PHONE_REQUIRED"),
            Self::WalkInPhoneRequired => (StatusCode::BAD_REQUEST, "WALK_IN_PHONE_REQUIRED"),
            Self::SaleAtLoss(_) => (StatusCode::BAD_REQUEST, "SALE_AT_LOSS"),
            Self::MarginBelowThreshold(_) => (StatusCode::BAD_REQUEST, "MARGIN_BELOW_THRESHOLD"),
            Self::BelowThreshold(_) => (StatusCode::BAD_REQUEST, "BELOW_THRESHOLD"),
            Self::PriceUnknown(_) => (StatusCode::BAD_REQUEST, "PRICE_UNKNOWN"),
            Self::CreditOfflineForbidden => (StatusCode::BAD_REQUEST, "CREDIT_OFFLINE_FORBIDDEN"),
            Self::SafeInsufficient(_) => (StatusCode::BAD_REQUEST, "SAFE_INSUFFICIENT"),
            Self::Unauthorized => (StatusCode::UNAUTHORIZED, "UNAUTHORIZED"),
            Self::InvalidCredentials => (StatusCode::UNAUTHORIZED, "INVALID_CREDENTIALS"),
            Self::Forbidden => (StatusCode::FORBIDDEN, "FORBIDDEN"),
            Self::AccountPending => (StatusCode::FORBIDDEN, "ACCOUNT_PENDING"),
            Self::PasswordChangeRequired => (StatusCode::FORBIDDEN, "PASSWORD_CHANGE_REQUIRED"),
            Self::NotFound(_) | Self::Database(sqlx::Error::RowNotFound) => {
                (StatusCode::NOT_FOUND, "NOT_FOUND")
            }
            Self::Conflict(_) => (StatusCode::CONFLICT, "CONFLICT"),
            Self::OpeningAlreadySet(_) => (StatusCode::CONFLICT, "OPENING_ALREADY_SET"),
            Self::UnsupportedFormat(_) => {
                (StatusCode::UNSUPPORTED_MEDIA_TYPE, "UNSUPPORTED_FORMAT")
            }
            Self::ServiceUnavailable(_) => (StatusCode::SERVICE_UNAVAILABLE, "SERVICE_UNAVAILABLE"),
            Self::Database(_) | Self::Internal(_) => {
                (StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL_ERROR")
            }
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code) = self.status_and_code();
        let message = self.public_message();
        (
            status,
            Json(json!({ "error": { "code": code, "message": message } })),
        )
            .into_response()
    }
}

pub type AppResult<T> = Result<T, AppError>;
