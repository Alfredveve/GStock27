use crate::{
    dto::{
        audit::AuditListParams,
        common::{DEFAULT_LIMIT, MAX_LIMIT, Page},
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{audit::AuditLogView, user::Role},
    repositories::audit_repo::{self, AuditFilter},
    state::AppState,
};

fn token<'a>(name: &str, v: Option<&'a str>) -> AppResult<Option<&'a str>> {
    match v.map(str::trim).filter(|s| !s.is_empty()) {
        None => Ok(None),
        Some(s)
            if s.len() <= 100
                && s.chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')) =>
        {
            Ok(Some(s))
        }
        Some(_) => Err(AppError::BadRequest(format!("{name} invalide"))),
    }
}

/// Lecture du journal d'audit : Admin (tout, `depot_id` facultatif) ou Superuser (un de ses
/// dépôts, `depot_id` obligatoire ; les entrées globales — utilisateurs, dépôts — restent Admin).
pub async fn list(
    state: &AppState,
    auth: &AuthUser,
    p: AuditListParams,
) -> AppResult<Page<AuditLogView>> {
    auth.require_role(&[Role::Admin, Role::Superuser])?;
    match p.depot_id {
        Some(d) => auth.ensure_depot_access(state, d).await?,
        None if auth.role == Role::Admin => {}
        None => return Err(AppError::BadRequest("depot_id requis".into())),
    }
    if let (Some(f), Some(t)) = (p.from, p.to)
        && f >= t
    {
        return Err(AppError::BadRequest(
            "période invalide : from < to requis".into(),
        ));
    }
    let category = token("category", p.category.as_deref())?;
    if category.is_some_and(|c| c.contains('.')) {
        return Err(AppError::BadRequest(
            "category : préfixe sans point (ex. sale)".into(),
        ));
    }
    let limit = p.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let offset = p.offset.unwrap_or(0).max(0);
    let items = audit_repo::list(
        &state.db,
        AuditFilter {
            depot_id: p.depot_id,
            user_id: p.user_id,
            category_like: category.map(|c| [c, ".%"].concat()),
            action: token("action", p.action.as_deref())?,
            entity_type: token("entity_type", p.entity_type.as_deref())?,
            entity_id: token("entity_id", p.entity_id.as_deref())?,
            from: p.from,
            to: p.to,
            limit,
            offset,
        },
    )
    .await?;
    Ok(Page {
        items,
        limit,
        offset,
    })
}
