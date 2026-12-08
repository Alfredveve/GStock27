use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::models::user::{Role, User};

// sqlx 0.9 n'accepte que des SQL `&'static str` (anti-injection) : colonnes listées en littéral.
pub async fn find_by_username(db: &PgPool, username: &str) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as::<_, User>(
        "SELECT id, username, full_name, password_hash, role, is_active, pending_approval, must_change_password, last_login_at, \
         created_at, updated_at FROM users WHERE lower(username) = lower($1)",
    )
    .bind(username)
    .fetch_optional(db)
    .await
}

pub async fn find_by_id(db: &PgPool, id: Uuid) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as::<_, User>(
        "SELECT id, username, full_name, password_hash, role, is_active, pending_approval, must_change_password, last_login_at, \
         created_at, updated_at FROM users WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(db)
    .await
}

pub async fn depot_ids(db: &PgPool, user_id: Uuid) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar("SELECT depot_id FROM user_depots WHERE user_id = $1 ORDER BY depot_id")
        .bind(user_id)
        .fetch_all(db)
        .await
}

pub async fn has_depot(db: &PgPool, user_id: Uuid, depot_id: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM user_depots WHERE user_id = $1 AND depot_id = $2)",
    )
    .bind(user_id)
    .bind(depot_id)
    .fetch_one(db)
    .await
}

pub async fn touch_last_login(db: &PgPool, user_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE users SET last_login_at = now() WHERE id = $1")
        .bind(user_id)
        .execute(db)
        .await
        .map(|_| ())
}

pub async fn list(
    db: &PgPool,
    updated_since: Option<DateTime<Utc>>,
    limit: i64,
    offset: i64,
) -> Result<Vec<User>, sqlx::Error> {
    sqlx::query_as::<_, User>(
        "SELECT id, username, full_name, password_hash, role, is_active, pending_approval, must_change_password, last_login_at, \
         created_at, updated_at FROM users \
         WHERE ($1::timestamptz IS NULL OR updated_at > $1) \
         ORDER BY updated_at, id LIMIT $2 OFFSET $3",
    )
    .bind(updated_since)
    .bind(limit)
    .bind(offset)
    .fetch_all(db)
    .await
}

/// Dépôts de plusieurs utilisateurs en une requête (évite le N+1 des listes).
pub async fn depot_ids_for(
    db: &PgPool,
    user_ids: &[Uuid],
) -> Result<Vec<(Uuid, Uuid)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT user_id, depot_id FROM user_depots WHERE user_id = ANY($1) ORDER BY depot_id",
    )
    .bind(user_ids)
    .fetch_all(db)
    .await
}

pub async fn find_for_update(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as::<_, User>(
        "SELECT id, username, full_name, password_hash, role, is_active, pending_approval, must_change_password, last_login_at, \
         created_at, updated_at FROM users WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

pub async fn depot_ids_tx(
    conn: &mut PgConnection,
    user_id: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar("SELECT depot_id FROM user_depots WHERE user_id = $1 ORDER BY depot_id")
        .bind(user_id)
        .fetch_all(conn)
        .await
}

pub async fn update_profile(
    conn: &mut PgConnection,
    id: Uuid,
    full_name: &str,
    role: Role,
    is_active: bool,
) -> Result<User, sqlx::Error> {
    sqlx::query_as::<_, User>(
        "UPDATE users SET full_name = $2, role = $3, is_active = $4, \n         pending_approval = pending_approval AND NOT $4 WHERE id = $1 \
         RETURNING id, username, full_name, password_hash, role, is_active, pending_approval, must_change_password, last_login_at, \
         created_at, updated_at",
    )
    .bind(id)
    .bind(full_name)
    .bind(role.as_str())
    .bind(is_active)
    .fetch_one(conn)
    .await
}

/// `must_change` : mot de passe temporaire, à changer à la prochaine connexion.
pub async fn set_password(
    conn: &mut PgConnection,
    id: Uuid,
    hash: &str,
    must_change: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE users SET password_hash = $2, must_change_password = $3 WHERE id = $1")
        .bind(id)
        .bind(hash)
        .bind(must_change)
        .execute(conn)
        .await
        .map(|_| ())
}

/// Remplace les dépôts autorisés (dépôts inexistants → violation FK → 400).
pub async fn set_depots(
    conn: &mut PgConnection,
    user_id: Uuid,
    depot_ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM user_depots WHERE user_id = $1")
        .bind(user_id)
        .execute(&mut *conn)
        .await?;
    sqlx::query(
        "INSERT INTO user_depots (user_id, depot_id) \
         SELECT $1, d FROM UNNEST($2::uuid[]) AS d ON CONFLICT DO NOTHING",
    )
    .bind(user_id)
    .bind(depot_ids)
    .execute(conn)
    .await
    .map(|_| ())
}

/// Nombre d'Admins actifs, verrou consultatif inclus (sérialise les changements d'Admin).
pub async fn lock_and_count_active_admins(conn: &mut PgConnection) -> Result<i64, sqlx::Error> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext('gstock27.admins'))")
        .execute(&mut *conn)
        .await?;
    sqlx::query_scalar("SELECT count(*) FROM users WHERE role = 'admin' AND is_active")
        .fetch_one(conn)
        .await
}

pub async fn admin_exists(conn: &mut PgConnection) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM users WHERE role = 'admin')")
        .fetch_one(conn)
        .await
}

pub async fn insert(
    conn: &mut PgConnection,
    username: &str,
    full_name: &str,
    password_hash: &str,
    role: Role,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO users (username, full_name, password_hash, role) \
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(username)
    .bind(full_name)
    .bind(password_hash)
    .bind(role.as_str())
    .fetch_one(conn)
    .await
}

/// Inscription en libre-service : compte Vendeur inactif, en attente d'activation.
pub async fn insert_pending(
    conn: &mut PgConnection,
    username: &str,
    full_name: &str,
    password_hash: &str,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO users (username, full_name, password_hash, role, is_active, pending_approval)          VALUES ($1, $2, $3, 'staff', FALSE, TRUE) RETURNING id",
    )
    .bind(username)
    .bind(full_name)
    .bind(password_hash)
    .fetch_one(conn)
    .await
}

/// Comptes en attente, verrou consultatif inclus (sérialise les inscriptions pour le plafond).
pub async fn lock_and_count_pending(conn: &mut PgConnection) -> Result<i64, sqlx::Error> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext('gstock27.signup'))")
        .execute(&mut *conn)
        .await?;
    sqlx::query_scalar("SELECT count(*) FROM users WHERE pending_approval")
        .fetch_one(conn)
        .await
}

pub async fn delete(conn: &mut PgConnection, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(id)
        .execute(conn)
        .await
        .map(|_| ())
}
