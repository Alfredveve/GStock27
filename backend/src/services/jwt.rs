use chrono::Utc;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::errors::{AppError, AppResult};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: Uuid,
    pub iat: i64,
    pub exp: i64,
}

pub struct JwtKeys {
    encoding: EncodingKey,
    decoding: DecodingKey,
    validation: Validation,
    pub ttl_seconds: i64,
}

impl JwtKeys {
    pub fn new(secret: &str, ttl_minutes: i64) -> AppResult<Self> {
        let encoding = EncodingKey::from_secret(secret.as_bytes())
            .map_err(|e| AppError::Internal(format!("clé JWT : {e}")))?;
        let decoding = DecodingKey::from_secret(secret.as_bytes())
            .map_err(|e| AppError::Internal(format!("clé JWT : {e}")))?;
        // Algorithme imposé : refuse tout autre `alg` (dont `none`).
        let mut validation = Validation::new(Algorithm::HS256);
        validation.leeway = 30;
        Ok(Self {
            encoding,
            decoding,
            validation,
            ttl_seconds: ttl_minutes.saturating_mul(60),
        })
    }

    pub fn issue(&self, user_id: Uuid) -> AppResult<String> {
        let now = Utc::now().timestamp();
        let claims = Claims {
            sub: user_id,
            iat: now,
            exp: now.saturating_add(self.ttl_seconds),
        };
        encode(&Header::new(Algorithm::HS256), &claims, &self.encoding)
            .map_err(|e| AppError::Internal(format!("émission JWT : {e}")))
    }

    pub fn verify(&self, token: &str) -> AppResult<Claims> {
        decode::<Claims>(token, &self.decoding, &self.validation)
            .map(|d| d.claims)
            .map_err(|_| AppError::Unauthorized)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &str = "0123456789abcdef0123456789abcdef";

    #[test]
    fn roundtrip() -> AppResult<()> {
        let keys = JwtKeys::new(SECRET, 5)?;
        let id = Uuid::new_v4();
        assert_eq!(keys.verify(&keys.issue(id)?)?.sub, id);
        Ok(())
    }

    #[test]
    fn rejects_other_secret_and_tampering() -> AppResult<()> {
        let keys = JwtKeys::new(SECRET, 5)?;
        let other = JwtKeys::new("fedcba9876543210fedcba9876543210", 5)?;
        let token = keys.issue(Uuid::new_v4())?;
        assert!(other.verify(&token).is_err());
        let mut tampered = token.clone();
        tampered.push('x');
        assert!(keys.verify(&tampered).is_err());
        Ok(())
    }

    #[test]
    fn rejects_expired() -> AppResult<()> {
        let keys = JwtKeys::new(SECRET, 5)?;
        let now = Utc::now().timestamp();
        let claims = Claims {
            sub: Uuid::new_v4(),
            iat: now - 7200,
            exp: now - 3600,
        };
        let token = encode(&Header::new(Algorithm::HS256), &claims, &keys.encoding)
            .map_err(|e| AppError::Internal(e.to_string()))?;
        assert!(keys.verify(&token).is_err());
        Ok(())
    }
}
