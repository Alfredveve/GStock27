use gstock27_backend::{
    config::Config,
    routes,
    services::{auth_service, jwt::JwtKeys, receivable_service, report_service},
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
    if !report_service::is_known_timezone(&db, &config.business_timezone).await? {
        return Err(format!("BUSINESS_TIMEZONE inconnu : {}", config.business_timezone).into());
    }
    let state = AppState {
        db,
        jwt,
        business_tz: config.business_timezone.as_str().into(),
    };
    // Préchargement des fuseaux horaires en tâche de fond (rapports / tableau de bord).
    let warm = state.clone();
    tokio::spawn(async move {
        if let Err(e) = report_service::warm_timezones(&warm).await {
            tracing::warn!(error = %e, "préchargement des fuseaux horaires impossible");
        }
    });
    // Relances clients en retard : contrôle toutes les heures (idempotent dans la journée).
    let reminders = state.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(std::time::Duration::from_secs(3600));
        loop {
            tick.tick().await;
            match receivable_service::remind_overdue(&reminders).await {
                Ok(0) => {}
                Ok(n) => tracing::info!(count = n, "relances clients créées"),
                Err(e) => tracing::warn!(error = %e, "relances clients impossibles"),
            }
        }
    });
    let app = match &config.static_dir {
        Some(dir) => {
            tracing::info!(dir = %dir.display(), "interface web servie par l'API");
            routes::router_with_static(state, dir)
        }
        None => routes::router(state),
    };
    let addr = format!("{}:{}", config.host, config.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("GStock27 API en écoute sur http://{addr}");
    axum::serve(listener, app).await?;
    Ok(())
}
