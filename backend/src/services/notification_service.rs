//! Notifications persistantes. Une alerte est écrite dans la transaction de l'opération qui la
//! cause (ex. sortie de stock) ; la lecture et le marquage ne concernent que l'utilisateur connecté.
use axum::http::StatusCode;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    dto::{
        common::{DEFAULT_LIMIT, MAX_LIMIT},
        notification::{NotificationListParams, NotificationPage, ReadAllResult},
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    repositories::notification_repo as repo,
    state::AppState,
};

pub const KIND_LOW_STOCK: &str = "low_stock";

/// Alerte « stock faible » pour tout le dépôt. Appelée quand une sortie fait passer le stock
/// d'un niveau au-dessus à un niveau au seuil d'alerte ou en dessous.
pub async fn low_stock_tx(
    conn: &mut PgConnection,
    depot_id: Uuid,
    product_name: &str,
    quantity_base: i64,
    min_quantity_base: i64,
) -> AppResult<()> {
    let message = format!(
        "« {product_name} » : {quantity_base} unité(s) de base restante(s), seuil d'alerte {min_quantity_base}."
    );
    repo::insert_for_depot(
        conn,
        depot_id,
        KIND_LOW_STOCK,
        "Stock faible",
        &message,
        Some("/stock"),
    )
    .await?;
    Ok(())
}

/// Notifications de l'utilisateur connecté (les plus récentes d'abord).
pub async fn list(
    state: &AppState,
    auth: &AuthUser,
    p: NotificationListParams,
) -> AppResult<NotificationPage> {
    let limit = p.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let offset = p.offset.unwrap_or(0).max(0);
    let items = repo::list(&state.db, auth.id(), p.unread_only, limit, offset).await?;
    let unread_count = repo::unread_count(&state.db, auth.id()).await?;
    Ok(NotificationPage {
        unread_count,
        items,
        limit,
        offset,
    })
}

/// Marque une notification comme lue. Absente ou appartenant à un autre utilisateur → 404.
pub async fn mark_read(state: &AppState, auth: &AuthUser, id: Uuid) -> AppResult<StatusCode> {
    if repo::mark_read(&state.db, auth.id(), id).await? == 0 {
        return Err(AppError::NotFound("notification introuvable".into()));
    }
    Ok(StatusCode::NO_CONTENT)
}

pub async fn mark_all_read(state: &AppState, auth: &AuthUser) -> AppResult<ReadAllResult> {
    let updated = repo::mark_all_read(&state.db, auth.id()).await?;
    Ok(ReadAllResult { updated })
}
