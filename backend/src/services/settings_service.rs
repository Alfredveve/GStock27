//! Paramètres de l'installation : devise unique (aucune conversion de montant).

use rust_decimal::Decimal;
use serde_json::json;
use std::str::FromStr;

use crate::{
    dto::{
        common::{money, required_text},
        settings::{Currency, MarginSettings, SetCurrency, SetMarginSettings},
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::user::Role,
    repositories::{
        audit_repo::{self, AuditEntry},
        settings_repo,
    },
    services::margin,
    state::AppState,
};

const MAX_DENOMINATIONS: usize = 20;

/// Devise courante (tout utilisateur connecté).
pub async fn get(state: &AppState) -> AppResult<Currency> {
    let mut conn = state.db.acquire().await?;
    Ok(settings_repo::currency(&mut conn).await?)
}

/// Admin : nouvelle devise, auditée `settings.currency` (avant / après).
pub async fn set(state: &AppState, auth: &AuthUser, req: SetCurrency) -> AppResult<Currency> {
    auth.require_role(&[Role::Admin])?;
    let new = validate(req)?;
    let mut tx = state.db.begin().await?;
    let old = settings_repo::lock_currency(&mut tx).await?;
    settings_repo::set_currency(&mut tx, &new).await?;
    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: None,
            action: "settings.currency",
            entity_type: "settings",
            entity_id: Some("currency".into()),
            old_values: Some(json!(old)),
            new_values: Some(json!(new)),
            reason: None,
            ip_address: None,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(new)
}

fn validate(req: SetCurrency) -> AppResult<Currency> {
    let code = req.code.trim().to_string();
    if code.len() != 3 || !code.chars().all(|c| c.is_ascii_uppercase()) {
        return Err(AppError::BadRequest(
            "code : 3 lettres majuscules (ex. GNF)".into(),
        ));
    }
    let label = required_text("libellé", &req.label, 8)?;
    if !(0..=4).contains(&req.decimals) {
        return Err(AppError::BadRequest("décimales : de 0 à 4".into()));
    }
    let scale = req.decimals.unsigned_abs() as u32;
    if req.denominations.is_empty() || req.denominations.len() > MAX_DENOMINATIONS {
        return Err(AppError::BadRequest(format!(
            "coupures : de 1 à {MAX_DENOMINATIONS}"
        )));
    }
    let mut denominations: Vec<Decimal> = Vec::with_capacity(req.denominations.len());
    for raw in &req.denominations {
        let d = Decimal::from_str(raw.trim())
            .map_err(|_| AppError::BadRequest(format!("coupure invalide : {raw:?}")))?;
        let d = money::validate("coupure", d)?;
        if d.is_zero() {
            return Err(AppError::BadRequest("coupure : montant > 0".into()));
        }
        if d.scale() > scale {
            return Err(AppError::BadRequest(format!(
                "coupure {d} : {scale} décimale(s) maximum pour cette devise"
            )));
        }
        if denominations.last().is_some_and(|prev| *prev <= d) {
            return Err(AppError::BadRequest(
                "coupures : strictement décroissantes".into(),
            ));
        }
        denominations.push(d);
    }
    Ok(Currency {
        code,
        label,
        decimals: req.decimals,
        denominations,
    })
}

/// Seuil de marge minimale global (tout utilisateur connecté).
pub async fn margin(state: &AppState) -> AppResult<MarginSettings> {
    let mut conn = state.db.acquire().await?;
    let min_margin_percent = settings_repo::margin(&mut conn).await?;
    Ok(MarginSettings { min_margin_percent })
}

/// Admin : nouveau seuil global (0 à 100 %, 4 décimales), audité `settings.margin` (avant / après).
pub async fn set_margin(
    state: &AppState,
    auth: &AuthUser,
    req: SetMarginSettings,
) -> AppResult<MarginSettings> {
    auth.require_role(&[Role::Admin])?;
    let percent = req.min_margin_percent.normalize();
    if !margin::is_valid_threshold(percent) {
        return Err(AppError::BadRequest(
            "seuil de marge : de 0 à 100 %, 4 décimales maximum".into(),
        ));
    }
    let mut tx = state.db.begin().await?;
    let old = settings_repo::lock_margin(&mut tx).await?;
    settings_repo::set_margin(&mut tx, percent).await?;
    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: None,
            action: "settings.margin",
            entity_type: "settings",
            entity_id: Some("margin".into()),
            old_values: Some(json!({ "min_margin_percent": old })),
            new_values: Some(json!({ "min_margin_percent": percent })),
            reason: None,
            ip_address: None,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(MarginSettings {
        min_margin_percent: percent,
    })
}
