use gstock27_backend::{
    config::Config,
    routes,
    services::{auth_service, jwt::JwtKeys},
    state::AppState,
};
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info,tower_http=debug")),
        )
        .init();

    let config = Config::from_env()?;

    let db = PgPoolOptions::new()
        .max_connections(config.db_max_connections)
        .connect(&config.database_url)
        .await?;
    sqlx::migrate!("./migrations").run(&db).await?;

    if let Some(admin) = &config.bootstrap_admin
        && auth_service::bootstrap_admin(&db, admin).await?
    {
        tracing::warn!(
            username = %admin.username,
            "premier Admin créé : retirer BOOTSTRAP_ADMIN_* du .env"
        );
    }

    let jwt = Arc::new(JwtKeys::new(&config.jwt_secret, config.jwt_ttl_minutes)?);
    let app = routes::router(AppState { db, jwt });
    let addr = format!("{}:{}", config.host, config.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("GStock27 API en écoute sur http://{addr}");
    axum::serve(listener, app).await?;
    Ok(())
}
