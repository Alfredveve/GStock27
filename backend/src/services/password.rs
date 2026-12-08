use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use std::sync::LazyLock;

use crate::errors::{AppError, AppResult};

pub const MIN_PASSWORD_LEN: usize = 8;
/// Borne haute : Argon2 est coûteux, et l'inscription est publique.
pub const MAX_PASSWORD_LEN: usize = 128;

/// Hash factice : vérifié quand l'utilisateur n'existe pas, pour un temps de réponse
/// identique (évite l'énumération des comptes par mesure de temps).
static DUMMY_HASH: LazyLock<Option<String>> =
    LazyLock::new(|| hash_sync("gstock27-dummy-password").ok());

fn hash_sync(password: &str) -> AppResult<String> {
    Argon2::default()
        .hash_password(password.as_bytes())
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(format!("hash mot de passe : {e}")))
}

fn verify_sync(password: &str, hash: &str) -> bool {
    Argon2::default()
        .verify_password(password.as_bytes(), hash)
        .is_ok()
}

pub fn validate_policy(password: &str) -> AppResult<()> {
    if password.chars().count() < MIN_PASSWORD_LEN {
        return Err(AppError::BadRequest(format!(
            "le mot de passe doit contenir au moins {MIN_PASSWORD_LEN} caractères"
        )));
    }
    if password.chars().count() > MAX_PASSWORD_LEN {
        return Err(AppError::BadRequest(format!(
            "le mot de passe doit contenir au plus {MAX_PASSWORD_LEN} caractères"
        )));
    }
    Ok(())
}

/// Argon2 est volontairement coûteux en CPU : exécuté hors du runtime async.
pub async fn hash(password: String) -> AppResult<String> {
    tokio::task::spawn_blocking(move || hash_sync(&password))
        .await
        .map_err(|e| AppError::Internal(format!("tâche hash : {e}")))?
}

/// `hash = None` (utilisateur inconnu) : vérifie contre le hash factice et renvoie `false`.
pub async fn verify(password: String, hash: Option<String>) -> AppResult<bool> {
    tokio::task::spawn_blocking(move || match hash {
        Some(h) => verify_sync(&password, &h),
        None => {
            if let Some(dummy) = DUMMY_HASH.as_deref() {
                let _ = verify_sync(&password, dummy);
            }
            false
        }
    })
    .await
    .map_err(|e| AppError::Internal(format!("tâche vérification : {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn hash_then_verify() -> AppResult<()> {
        let h = hash("Secret123!".into()).await?;
        assert!(h.starts_with("$argon2id$"));
        assert!(verify("Secret123!".into(), Some(h.clone())).await?);
        assert!(!verify("mauvais".into(), Some(h)).await?);
        Ok(())
    }

    #[tokio::test]
    async fn unknown_user_never_verifies() -> AppResult<()> {
        assert!(!verify("gstock27-dummy-password".into(), None).await?);
        Ok(())
    }

    #[test]
    fn policy_rejects_short_password() {
        assert!(validate_policy("court").is_err());
        assert!(validate_policy("assezlong").is_ok());
    }
}
