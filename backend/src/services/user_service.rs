use serde_json::json;
use std::collections::HashMap;
use uuid::Uuid;

use crate::{
    dto::{
        common::{ListParams, Page, required_text},
        user::{ChangePassword, CreateUser, ResetPassword, UpdateUser, UserResponse},
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::user::Role,
    repositories::{
        audit_repo::{self, AuditEntry},
        password_reset_repo, user_repo,
    },
    services::password,
    state::AppState,
};

pub const FULL_NAME_MAX: usize = 120;

pub fn validate_username(raw: &str) -> AppResult<String> {
    let u = raw.trim();
    let ok_len = (3..=50).contains(&u.chars().count());
    let ok_chars = u
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
    if ok_len && ok_chars {
        Ok(u.to_string())
    } else {
        Err(AppError::BadRequest(
            "username : 3 à 50 caractères parmi lettres, chiffres, '.', '_' et '-'".into(),
        ))
    }
}

/// Un Admin a accès à tous les dépôts : on ne stocke pas de liste pour lui.
fn effective_depots(role: Role, ids: Vec<Uuid>) -> Vec<Uuid> {
    if role == Role::Admin { Vec::new() } else { ids }
}

fn audit<'a>(
    auth: &AuthUser,
    action: &'a str,
    target: Uuid,
    old: Option<serde_json::Value>,
    new: Option<serde_json::Value>,
) -> AuditEntry<'a> {
    AuditEntry {
        user_id: Some(auth.id()),
        depot_id: None,
        action,
        entity_type: "user",
        entity_id: Some(target.to_string()),
        old_values: old,
        new_values: new,
        reason: None,
        ip_address: None,
    }
}

pub async fn list(
    state: &AppState,
    auth: &AuthUser,
    p: ListParams,
) -> AppResult<Page<UserResponse>> {
    auth.require_role(&[Role::Admin])?;
    let users = user_repo::list(&state.db, p.updated_since, p.limit(), p.offset()).await?;
    let ids: Vec<Uuid> = users.iter().map(|u| u.id).collect();
    let mut depots: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for (user_id, depot_id) in user_repo::depot_ids_for(&state.db, &ids).await? {
        depots.entry(user_id).or_default().push(depot_id);
    }
    Ok(Page {
        items: users
            .into_iter()
            .map(|u| {
                let d = depots.remove(&u.id).unwrap_or_default();
                UserResponse::new(u, d)
            })
            .collect(),
        limit: p.limit(),
        offset: p.offset(),
    })
}

pub async fn get(state: &AppState, auth: &AuthUser, id: Uuid) -> AppResult<UserResponse> {
    if auth.id() != id {
        auth.require_role(&[Role::Admin])?;
    }
    let user = user_repo::find_by_id(&state.db, id)
        .await?
        .ok_or_else(|| AppError::NotFound("utilisateur introuvable".into()))?;
    let depots = user_repo::depot_ids(&state.db, id).await?;
    Ok(UserResponse::new(user, depots))
}

pub async fn create(state: &AppState, auth: &AuthUser, req: CreateUser) -> AppResult<UserResponse> {
    auth.require_role(&[Role::Admin])?;
    let username = validate_username(&req.username)?;
    let full_name = required_text("full_name", &req.full_name, FULL_NAME_MAX)?;
    password::validate_policy(&req.password)?;
    let hash = password::hash(req.password).await?;
    let depots = effective_depots(req.role, req.depot_ids);

    let mut tx = state.db.begin().await?;
    let id = user_repo::insert(&mut tx, &username, &full_name, &hash, req.role).await?;
    user_repo::set_depots(&mut tx, id, &depots).await?;
    audit_repo::insert(
        &mut tx,
        audit(
            auth,
            "user.create",
            id,
            None,
            Some(json!({
                "username": username, "full_name": full_name,
                "role": req.role, "depot_ids": depots
            })),
        ),
    )
    .await?;
    tx.commit().await?;
    get(state, auth, id).await
}

pub async fn update(
    state: &AppState,
    auth: &AuthUser,
    id: Uuid,
    req: UpdateUser,
) -> AppResult<UserResponse> {
    auth.require_role(&[Role::Admin])?;

    let mut tx = state.db.begin().await?;
    let old = user_repo::find_for_update(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::NotFound("utilisateur introuvable".into()))?;
    let old_role = old.role().map_err(AppError::Internal)?;
    let old_depots = user_repo::depot_ids_tx(&mut tx, id).await?;

    let full_name = match &req.full_name {
        Some(v) => required_text("full_name", v, FULL_NAME_MAX)?,
        None => old.full_name.clone(),
    };
    let role = req.role.unwrap_or(old_role);
    let is_active = req.is_active.unwrap_or(old.is_active);

    // Anti-verrouillage : pas d'auto-rétrogradation ni d'auto-désactivation.
    if id == auth.id() && (role != Role::Admin || !is_active) {
        return Err(AppError::BadRequest(
            "vous ne pouvez pas retirer votre propre rôle Admin ni désactiver votre compte".into(),
        ));
    }
    // Il doit toujours rester au moins un Admin actif.
    let loses_admin =
        old_role == Role::Admin && old.is_active && (role != Role::Admin || !is_active);
    if loses_admin && user_repo::lock_and_count_active_admins(&mut tx).await? <= 1 {
        return Err(AppError::Conflict(
            "impossible : dernier Admin actif".into(),
        ));
    }

    let new_depots = match (role, req.depot_ids) {
        (Role::Admin, _) => Vec::new(),
        (_, Some(ids)) => ids,
        (_, None) => old_depots.clone(),
    };
    // Activation d'une inscription : rôle et dépôts choisis par l'Admin à ce moment.
    let approves = old.pending_approval && is_active;
    if approves && role != Role::Admin && new_depots.is_empty() {
        return Err(AppError::BadRequest(
            "activation : choisissez au moins un dépôt autorisé".into(),
        ));
    }
    let saved = user_repo::update_profile(&mut tx, id, &full_name, role, is_active).await?;
    if new_depots != old_depots {
        user_repo::set_depots(&mut tx, id, &new_depots).await?;
    }

    let action = if approves {
        "user.approve"
    } else if old.is_active && !is_active {
        "user.deactivate"
    } else if old_role != role {
        "user.role_change"
    } else {
        "user.update"
    };
    audit_repo::insert(
        &mut tx,
        audit(
            auth,
            action,
            id,
            Some(json!({
                "full_name": old.full_name, "role": old_role,
                "is_active": old.is_active, "depot_ids": old_depots
            })),
            Some(json!({
                "full_name": saved.full_name, "role": role,
                "is_active": saved.is_active, "depot_ids": new_depots
            })),
        ),
    )
    .await?;
    tx.commit().await?;
    Ok(UserResponse::new(
        saved,
        user_repo::depot_ids(&state.db, id).await?,
    ))
}

/// Réinitialisation par un Admin (sans connaître l'ancien mot de passe).
pub async fn reset_password(
    state: &AppState,
    auth: &AuthUser,
    id: Uuid,
    req: ResetPassword,
) -> AppResult<()> {
    auth.require_role(&[Role::Admin])?;
    password::validate_policy(&req.new_password)?;
    let hash = password::hash(req.new_password).await?;

    let mut tx = state.db.begin().await?;
    user_repo::find_for_update(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::NotFound("utilisateur introuvable".into()))?;
    // Mot de passe connu de l'Admin : temporaire, sauf s'il réinitialise le sien.
    user_repo::set_password(&mut tx, id, &hash, id != auth.id()).await?;
    let request_id = password_reset_repo::resolve_for_user(&mut tx, id, auth.id()).await?;
    audit_repo::insert(
        &mut tx,
        audit(
            auth,
            "user.password_reset",
            id,
            None,
            Some(json!({ "temporary": id != auth.id(), "request_id": request_id })),
        ),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

/// Changement de son propre mot de passe (ancien mot de passe exigé).
pub async fn change_password(
    state: &AppState,
    auth: &AuthUser,
    req: ChangePassword,
) -> AppResult<()> {
    let ok = password::verify(
        req.current_password.clone(),
        Some(auth.user.password_hash.clone()),
    )
    .await?;
    if !ok {
        return Err(AppError::BadRequest("mot de passe actuel incorrect".into()));
    }
    password::validate_policy(&req.new_password)?;
    if req.new_password == req.current_password {
        return Err(AppError::BadRequest(
            "le nouveau mot de passe doit différer de l'actuel".into(),
        ));
    }
    let hash = password::hash(req.new_password).await?;

    let mut tx = state.db.begin().await?;
    user_repo::set_password(&mut tx, auth.id(), &hash, false).await?;
    audit_repo::insert(
        &mut tx,
        audit(auth, "user.password_change", auth.id(), None, None),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
