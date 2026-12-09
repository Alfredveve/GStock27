use serde_json::json;
use uuid::Uuid;

use crate::{
    dto::{
        common::{ListParams, Page, required_text},
        depot::{CreateDepot, DepotResponse, UpdateDepot},
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{depot::DepotKind, user::Role},
    repositories::{
        audit_repo::{self, AuditEntry},
        depot_repo::{self, NewDepot},
        treasury_repo,
    },
    state::AppState,
};

const CODE_MAX: usize = 20;
const NAME_MAX: usize = 120;
const FREE_TEXT_MAX: usize = 255;

/// Texte optionnel : trim, vide → None.
fn optional_text(field: &str, value: Option<&str>) -> AppResult<Option<String>> {
    match value.map(str::trim).filter(|v| !v.is_empty()) {
        None => Ok(None),
        Some(v) => required_text(field, v, FREE_TEXT_MAX).map(Some),
    }
}

pub async fn list(
    state: &AppState,
    auth: &AuthUser,
    p: ListParams,
) -> AppResult<Page<DepotResponse>> {
    let scope = (auth.role != Role::Admin).then(|| auth.id());
    let items = depot_repo::list(&state.db, scope, p.updated_since, p.limit(), p.offset()).await?;
    Ok(Page {
        items: items.into_iter().map(Into::into).collect(),
        limit: p.limit(),
        offset: p.offset(),
    })
}

pub async fn get(state: &AppState, auth: &AuthUser, id: Uuid) -> AppResult<DepotResponse> {
    auth.ensure_depot_access(state, id).await?;
    let mut conn = state.db.acquire().await?;
    depot_repo::find(&mut conn, id)
        .await?
        .map(Into::into)
        .ok_or_else(|| AppError::NotFound("dépôt introuvable".into()))
}

pub async fn create(
    state: &AppState,
    auth: &AuthUser,
    req: CreateDepot,
) -> AppResult<DepotResponse> {
    auth.require_role(&[Role::Admin])?;
    let code = required_text("code", &req.code, CODE_MAX)?;
    let name = required_text("name", &req.name, NAME_MAX)?;
    let address = optional_text("address", req.address.as_deref())?;
    let phone = optional_text("phone", req.phone.as_deref())?;

    let mut tx = state.db.begin().await?;
    let depot = depot_repo::insert(
        &mut tx,
        NewDepot {
            code: &code,
            name: &name,
            kind: req.kind.unwrap_or(DepotKind::Depot).as_str(),
            address: address.as_deref(),
            phone: phone.as_deref(),
        },
    )
    .await?;
    // Chaque dépôt a son coffre (trésorerie), créé dans la même transaction.
    treasury_repo::insert_safe(&mut tx, depot.id, &depot.code).await?;
    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: Some(depot.id),
            action: "depot.create",
            entity_type: "depot",
            entity_id: Some(depot.id.to_string()),
            old_values: None,
            new_values: Some(json!(depot)),
            reason: None,
            ip_address: None,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(depot.into())
}

pub async fn update(
    state: &AppState,
    auth: &AuthUser,
    id: Uuid,
    req: UpdateDepot,
) -> AppResult<DepotResponse> {
    auth.require_role(&[Role::Admin])?;

    let mut tx = state.db.begin().await?;
    let old = depot_repo::find_for_update(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::NotFound("dépôt introuvable".into()))?;

    let mut new = old.clone();
    if let Some(v) = &req.code {
        new.code = required_text("code", v, CODE_MAX)?;
    }
    if let Some(v) = &req.name {
        new.name = required_text("name", v, NAME_MAX)?;
    }
    if let Some(k) = req.kind {
        new.kind = k.as_str().to_string();
    }
    if req.address.is_some() {
        new.address = optional_text("address", req.address.as_deref())?;
    }
    if req.phone.is_some() {
        new.phone = optional_text("phone", req.phone.as_deref())?;
    }
    if let Some(a) = req.is_active {
        new.is_active = a;
    }

    let saved = depot_repo::update(&mut tx, &new).await?;
    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: Some(id),
            action: if old.is_active && !saved.is_active {
                "depot.deactivate"
            } else {
                "depot.update"
            },
            entity_type: "depot",
            entity_id: Some(id.to_string()),
            old_values: Some(json!(old)),
            new_values: Some(json!(saved)),
            reason: None,
            ip_address: None,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(saved.into())
}
