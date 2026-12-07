use sqlx::PgPool;
use std::sync::Arc;

use crate::services::jwt::JwtKeys;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub jwt: Arc<JwtKeys>,
}
