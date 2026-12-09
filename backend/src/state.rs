use sqlx::PgPool;
use std::sync::Arc;

use crate::services::jwt::JwtKeys;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub jwt: Arc<JwtKeys>,
    /// Fuseau métier (IANA) : bornes des mois de commission et dates d'effet des taux.
    pub business_tz: Arc<str>,
}
