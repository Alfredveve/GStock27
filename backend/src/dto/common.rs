use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::IntoParams;

pub const DEFAULT_LIMIT: i64 = 50;
pub const MAX_LIMIT: i64 = 200;

/// Pagination + synchronisation incrémentale (`updated_since`), tri stable `updated_at, id`.
#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListParams {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
    pub updated_since: Option<DateTime<Utc>>,
}

impl ListParams {
    pub fn limit(&self) -> i64 {
        self.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT)
    }
    pub fn offset(&self) -> i64 {
        self.offset.unwrap_or(0).max(0)
    }
}

#[derive(Debug, Serialize)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub limit: i64,
    pub offset: i64,
}

/// Normalise un champ texte obligatoire (trim, non vide, longueur max).
pub fn required_text(field: &str, value: &str, max: usize) -> crate::errors::AppResult<String> {
    let v = value.trim();
    if v.is_empty() {
        return Err(crate::errors::AppError::BadRequest(format!(
            "{field} est obligatoire"
        )));
    }
    if v.chars().count() > max {
        return Err(crate::errors::AppError::BadRequest(format!(
            "{field} : {max} caractères maximum"
        )));
    }
    Ok(v.to_string())
}

/// Motif LIKE « contient » avec jokers échappés (`ESCAPE '\'`).
pub fn like_pattern(term: &str) -> String {
    let escaped = term
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{escaped}%")
}

/// Texte facultatif : espaces retirés, vide → None, longueur bornée.
pub fn optional_text(
    field: &str,
    v: Option<&str>,
    max: usize,
) -> crate::errors::AppResult<Option<String>> {
    match v.map(str::trim).filter(|s| !s.is_empty()) {
        Some(s) if s.chars().count() > max => Err(crate::errors::AppError::BadRequest(format!(
            "{field} : {max} caractères maximum"
        ))),
        other => Ok(other.map(str::to_owned)),
    }
}

/// Champ PATCH « effaçable » : absent → `None`, `null` → `Some(None)`, valeur → `Some(Some(v))`.
/// À utiliser avec `#[serde(default, deserialize_with = "double_option")]`.
pub fn double_option<'de, T, D>(d: D) -> Result<Option<Option<T>>, D::Error>
where
    T: Deserialize<'de>,
    D: serde::Deserializer<'de>,
{
    Option::<T>::deserialize(d).map(Some)
}

/// Montants : chaînes JSON uniquement (`"1250.50"`), jamais de nombre JSON (flottant).
pub mod money {
    use rust_decimal::Decimal;
    use serde::{Deserialize, Deserializer, de::Error};
    use std::str::FromStr;

    use crate::errors::{AppError, AppResult};

    /// Échelle maximale acceptée (au-delà : rejet, jamais d'arrondi silencieux).
    pub const MAX_SCALE: u32 = 4;

    fn parse<E: Error>(s: &str) -> Result<Decimal, E> {
        Decimal::from_str(s.trim()).map_err(|_| E::custom(format!("montant invalide : {s:?}")))
    }

    /// `Option<Decimal>` : absent/`null` → None, `"12.5"` → Some.
    pub fn opt<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Decimal>, D::Error> {
        Option::<String>::deserialize(d)?
            .map(|s| parse(&s))
            .transpose()
    }

    /// Montant obligatoire : `"12.5"` uniquement.
    pub fn req<'de, D: Deserializer<'de>>(d: D) -> Result<Decimal, D::Error> {
        let s = String::deserialize(d)?;
        parse(&s)
    }

    /// PATCH : absent → None, `null` → Some(None), `"12.5"` → Some(Some).
    /// À utiliser avec `#[serde(default, deserialize_with = "money::patch")]`.
    pub fn patch<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Option<Decimal>>, D::Error> {
        Ok(Some(opt(d)?))
    }

    /// Montant ≥ 0 et au plus `MAX_SCALE` décimales significatives.
    pub fn validate(field: &str, v: Decimal) -> AppResult<Decimal> {
        let v = v.normalize();
        if v.is_sign_negative() && !v.is_zero() {
            return Err(AppError::BadRequest(format!(
                "{field} doit être positif ou nul"
            )));
        }
        if v.scale() > MAX_SCALE {
            return Err(AppError::BadRequest(format!(
                "{field} : {MAX_SCALE} décimales maximum"
            )));
        }
        Ok(v)
    }

    pub fn validate_opt(field: &str, v: Option<Decimal>) -> AppResult<Option<Decimal>> {
        v.map(|d| validate(field, d)).transpose()
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use serde::Deserialize;

        #[derive(Deserialize)]
        struct T {
            #[serde(default, deserialize_with = "opt")]
            p: Option<Decimal>,
        }

        #[test]
        fn accepts_strings_rejects_json_numbers() {
            let t: Result<T, _> = serde_json::from_str(r#"{"p":"1250.5"}"#);
            assert_eq!(t.ok().and_then(|t| t.p), Decimal::from_str("1250.5").ok());
            assert!(serde_json::from_str::<T>(r#"{"p":0.1}"#).is_err());
            assert!(serde_json::from_str::<T>(r#"{"p":"abc"}"#).is_err());
            assert!(matches!(
                serde_json::from_str::<T>(r#"{}"#),
                Ok(T { p: None })
            ));
        }

        #[test]
        fn validate_scale_and_sign() -> AppResult<()> {
            assert_eq!(
                validate(
                    "p",
                    Decimal::from_str("1.50000").map_err(|e| AppError::Internal(e.to_string()))?
                )?
                .to_string(),
                "1.5"
            );
            assert!(validate("p", Decimal::new(12345, 5)).is_err());
            assert!(validate("p", Decimal::new(-1, 0)).is_err());
            assert!(validate("p", Decimal::ZERO).is_ok());
            Ok(())
        }
    }
}
