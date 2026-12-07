use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub const DEFAULT_LIMIT: i64 = 50;
pub const MAX_LIMIT: i64 = 200;

/// Pagination + synchronisation incrémentale (`updated_since`), tri stable `updated_at, id`.
#[derive(Debug, Default, Deserialize)]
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
