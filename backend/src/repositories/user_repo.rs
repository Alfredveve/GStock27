use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::models::user::{Role, User};

// sqlx 0.9 n'accepte que des SQL `&'static str` (anti-injection) : colonnes listées en littéral.
pub async fn find_by_username(db: &PgPool, username: &str) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as::<_, User>(
        "SELECT id, username, full_name, password_hash, role, is_active, last_login_at, \
         created_at, updated_at FROM users WHERE lower(username) = lower($1)",
    )
    .bind(username)
    .fetch_optional(db)
    .await
}

pub async fn find_by_id(db: &PgPool, id: Uuid) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as::<_, User>(
        "SELECT id, username, full_name, password_hash, role, is_active, last_login_at, \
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
