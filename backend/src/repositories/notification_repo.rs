use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::models::notification::NotificationRow;

/// Diffuse une notification à tous les destinataires d'un dépôt (utilisateurs actifs ayant accès :
/// Admin = tous les dépôts, sinon `user_depots`). Dans la transaction de l'écriture qui la produit.
pub async fn insert_for_depot(
    conn: &mut PgConnection,
    depot_id: Uuid,
    kind: &'static str,
    title: &str,
    message: &str,
    link: Option<&str>,
) -> Result<u64, sqlx::Error> {
    sqlx::query(
        "INSERT INTO notifications (recipient_id, depot_id, kind, title, message, link) \
         SELECT u.id, $1, $2, $3, $4, $5 FROM users u \
         WHERE u.is_active AND (u.role = 'admin' OR EXISTS ( \
           SELECT 1 FROM user_depots ud WHERE ud.user_id = u.id AND ud.depot_id = $1))",
    )
    .bind(depot_id)
    .bind(kind)
    .bind(title)
    .bind(message)
    .bind(link)
    .execute(conn)
    .await
    .map(|r| r.rows_affected())
}

pub async fn list(
    db: &PgPool,
    user_id: Uuid,
    unread_only: bool,
    limit: i64,
    offset: i64,
) -> Result<Vec<NotificationRow>, sqlx::Error> {
    sqlx::query_as::<_, NotificationRow>(
        "SELECT id, depot_id, kind, title, message, link, read_at, created_at \
         FROM notifications \
         WHERE recipient_id = $1 AND (NOT $2 OR read_at IS NULL) \
         ORDER BY created_at DESC, id DESC LIMIT $3 OFFSET $4",
    )
    .bind(user_id)
    .bind(unread_only)
    .bind(limit)
    .bind(offset)
    .fetch_all(db)
    .await
}

pub async fn unread_count(db: &PgPool, user_id: Uuid) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM notifications WHERE recipient_id = $1 AND read_at IS NULL",
    )
    .bind(user_id)
    .fetch_one(db)
    .await
}

/// Marque lue (sans effet si déjà lue). 0 ligne = absente ou pas à cet utilisateur.
pub async fn mark_read(db: &PgPool, user_id: Uuid, id: Uuid) -> Result<u64, sqlx::Error> {
    sqlx::query(
        "UPDATE notifications SET read_at = COALESCE(read_at, now()) \
         WHERE id = $1 AND recipient_id = $2",
    )
    .bind(id)
    .bind(user_id)
    .execute(db)
    .await
    .map(|r| r.rows_affected())
}

pub async fn mark_all_read(db: &PgPool, user_id: Uuid) -> Result<u64, sqlx::Error> {
    sqlx::query(
        "UPDATE notifications SET read_at = now() \
         WHERE recipient_id = $1 AND read_at IS NULL",
    )
    .bind(user_id)
    .execute(db)
    .await
    .map(|r| r.rows_affected())
}

/// Notification globale pour les Admin et Superuser actifs, au plus une par lien et par jour métier
/// (relances répétées sans doublon). Renvoie le nombre de notifications créées.
pub async fn insert_for_managers_once(
    conn: &mut PgConnection,
    kind: &'static str,
    title: &str,
    message: &str,
    link: &str,
    tz: &str,
) -> Result<u64, sqlx::Error> {
    // Verrou par relance : plusieurs instances de l'API se sérialisent ; la seconde voit la
    // notification déjà validée par la première (NOT EXISTS ci-dessous).
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(format!("notif:{kind}:{link}"))
        .execute(&mut *conn)
        .await?;
    sqlx::query(
        "INSERT INTO notifications (recipient_id, depot_id, kind, title, message, link) \
         SELECT u.id, NULL::uuid, $1, $2, $3, $4 FROM users u \
         WHERE u.is_active AND u.role IN ('admin', 'superuser') AND NOT EXISTS ( \
           SELECT 1 FROM notifications n WHERE n.recipient_id = u.id AND n.kind = $1 AND n.link = $4 \
             AND (n.created_at AT TIME ZONE $5)::date = (now() AT TIME ZONE $5)::date)",
    )
    .bind(kind)
    .bind(title)
    .bind(message)
    .bind(link)
    .bind(tz)
    .execute(conn)
    .await
    .map(|r| r.rows_affected())
}
