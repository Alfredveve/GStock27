use std::{env, path::PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("variable d'environnement manquante : {0}")]
    Missing(&'static str),
    #[error("variable d'environnement invalide : {0}")]
    Invalid(&'static str),
}

/// Longueur minimale du secret JWT (HS256 : au moins 256 bits).
const MIN_JWT_SECRET_LEN: usize = 32;

#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    pub host: String,
    pub port: u16,
    pub db_max_connections: u32,
    pub jwt_secret: String,
    pub jwt_ttl_minutes: i64,
    /// Fuseau métier (IANA, défaut `UTC`), validé au démarrage contre `pg_timezone_names`.
    pub business_timezone: String,
    /// Création du premier Admin au démarrage (ignorée si un Admin existe déjà).
    pub bootstrap_admin: Option<BootstrapAdmin>,
    /// Interface web compilée (`frontend/dist`) servie par l'API (production) ; absente = API seule.
    pub static_dir: Option<PathBuf>,
}

#[derive(Clone)]
pub struct BootstrapAdmin {
    pub username: String,
    pub password: String,
}

// Debug manuel : ne jamais afficher secrets / mots de passe dans les logs.
impl std::fmt::Debug for Config {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Config")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("db_max_connections", &self.db_max_connections)
            .field("jwt_ttl_minutes", &self.jwt_ttl_minutes)
            .field("business_timezone", &self.business_timezone)
            .field("bootstrap_admin", &self.bootstrap_admin.is_some())
            .field("static_dir", &self.static_dir)
            .finish_non_exhaustive()
    }
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        let database_url =
            env::var("DATABASE_URL").map_err(|_| ConfigError::Missing("DATABASE_URL"))?;
        let host = env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
        let port = parse_or("PORT", 8081)?;
        let db_max_connections = parse_or("DB_MAX_CONNECTIONS", 10)?;

        let jwt_secret = env::var("JWT_SECRET").map_err(|_| ConfigError::Missing("JWT_SECRET"))?;
        if jwt_secret.len() < MIN_JWT_SECRET_LEN {
            return Err(ConfigError::Invalid("JWT_SECRET (32 caractères minimum)"));
        }
        // Valeur d'exemple de `.env.example` : quiconque la connaît forge des jetons.
        if jwt_secret.starts_with("change-me") {
            return Err(ConfigError::Invalid(
                "JWT_SECRET (valeur d'exemple : générer un secret, ex. openssl rand -hex 32)",
            ));
        }
        let jwt_ttl_minutes = parse_or("JWT_TTL_MINUTES", 480)?;
        if jwt_ttl_minutes <= 0 {
            return Err(ConfigError::Invalid("JWT_TTL_MINUTES"));
        }

        let business_timezone = env::var("BUSINESS_TIMEZONE")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "UTC".to_string());
        if business_timezone.len() > 64 {
            return Err(ConfigError::Invalid("BUSINESS_TIMEZONE"));
        }

        let bootstrap_admin = match (
            env::var("BOOTSTRAP_ADMIN_USERNAME")
                .ok()
                .filter(|s| !s.trim().is_empty()),
            env::var("BOOTSTRAP_ADMIN_PASSWORD")
                .ok()
                .filter(|s| !s.is_empty()),
        ) {
            (Some(username), Some(password)) => Some(BootstrapAdmin { username, password }),
            (None, None) => None,
            _ => {
                return Err(ConfigError::Invalid(
                    "BOOTSTRAP_ADMIN_USERNAME/PASSWORD (les deux requis)",
                ));
            }
        };

        let static_dir = match env::var("STATIC_DIR").ok().filter(|s| !s.trim().is_empty()) {
            Some(dir) => {
                let dir = PathBuf::from(dir.trim());
                if !dir.join("index.html").is_file() {
                    return Err(ConfigError::Invalid(
                        "STATIC_DIR (dossier sans index.html : lancer npm run build)",
                    ));
                }
                Some(dir)
            }
            None => None,
        };

        Ok(Self {
            database_url,
            host,
            port,
            db_max_connections,
            jwt_secret,
            jwt_ttl_minutes,
            business_timezone,
            bootstrap_admin,
            static_dir,
        })
    }
}

fn parse_or<T: std::str::FromStr>(key: &'static str, default: T) -> Result<T, ConfigError> {
    match env::var(key) {
        Ok(v) => v.parse().map_err(|_| ConfigError::Invalid(key)),
        Err(_) => Ok(default),
    }
}
