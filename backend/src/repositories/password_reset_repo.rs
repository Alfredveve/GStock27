use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::dto::user::PasswordResetRequestView;

/// Ouvre une demande ; ignorée (aucune ligne) si une demande est déjà ouverte.
pub async fn insert_open(
    conn: &mut PgConnection,
    user_id: Uuid,
    message: Option<&str>,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO password_reset_requests (user_id, message) VALUES ($1, $2) \
         ON CONFLICT (user_id) WHERE status = 'open' DO NOTHING RETURNING id",
    )
    .bind(user_id)
    .bind(message)
    .fetch_optional(conn)
    .await
}

pub async fn list_open(db: &PgPool) -> Result<Vec<PasswordResetRequestView>, sqlx::Error> {
    sqlx::query_as::<_, PasswordResetRequestView>(
        "SELECT r.id, r.user_id, u.username, u.full_name, r.message, r.created_at \
         FROM password_reset_requests r JOIN users u ON u.id = r.user_id \
         WHERE r.status = 'open' ORDER BY r.created_at, r.id",
    )
    .fetch_all(db)
    .await
}

/// Clôt la demande ouverte `id` ; renvoie l'utilisateur concerné (None si déjà traitée).
pub async fn close(
    conn: &mut PgConnection,
    id: Uuid,
    status: &'static str,
    by: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "UPDATE password_reset_requests SET status = $2, resolved_at = now(), resolved_by = $3 \
         WHERE id = $1 AND status = 'open' RETURNING user_id",
    )
    .bind(id)
    .bind(status)
    .bind(by)
    .fetch_optional(conn)
    .await
}

/// Réinitialisation faite par un Admin : la demande ouverte de l'utilisateur est résolue.
pub async fn resolve_for_user(
    conn: &mut PgConnection,
    user_id: Uuid,
    by: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "UPDATE password_reset_requests SET status = 'resolved', resolved_at = now(), \
         resolved_by = $2 WHERE user_id = $1 AND status = 'open' RETURNING id",
    )
    .bind(user_id)
    .bind(by)
    .fetch_optional(conn)
    .await
}
