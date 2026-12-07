use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::models::depot::Depot;

/// Liste paginée. `user_id = Some` : restreint aux dépôts de `user_depots` (non-Admin).
pub async fn list(
    db: &PgPool,
    user_id: Option<Uuid>,
    updated_since: Option<DateTime<Utc>>,
    limit: i64,
    offset: i64,
) -> Result<Vec<Depot>, sqlx::Error> {
    sqlx::query_as::<_, Depot>(
        "SELECT d.id, d.code, d.name, d.kind, d.address, d.phone, d.is_active, d.created_at, d.updated_at \
         FROM depots d \
         WHERE ($1::uuid IS NULL OR EXISTS ( \
                   SELECT 1 FROM user_depots ud WHERE ud.depot_id = d.id AND ud.user_id = $1)) \
           AND ($2::timestamptz IS NULL OR d.updated_at > $2) \
         ORDER BY d.updated_at, d.id \
         LIMIT $3 OFFSET $4",
    )
    .bind(user_id)
    .bind(updated_since)
    .bind(limit)
    .bind(offset)
    .fetch_all(db)
    .await
}

pub async fn find(conn: &mut PgConnection, id: Uuid) -> Result<Option<Depot>, sqlx::Error> {
    sqlx::query_as::<_, Depot>(
        "SELECT id, code, name, kind, address, phone, is_active, created_at, updated_at \
         FROM depots WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

/// Variante verrouillante (`FOR UPDATE`) pour lire l'état avant modification.
pub async fn find_for_update(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<Depot>, sqlx::Error> {
    sqlx::query_as::<_, Depot>(
        "SELECT id, code, name, kind, address, phone, is_active, created_at, updated_at \
         FROM depots WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

pub struct NewDepot<'a> {
    pub code: &'a str,
    pub name: &'a str,
    pub kind: &'a str,
    pub address: Option<&'a str>,
    pub phone: Option<&'a str>,
}

pub async fn insert(conn: &mut PgConnection, d: NewDepot<'_>) -> Result<Depot, sqlx::Error> {
    sqlx::query_as::<_, Depot>(
        "INSERT INTO depots (code, name, kind, address, phone) VALUES ($1, $2, $3, $4, $5) \
         RETURNING id, code, name, kind, address, phone, is_active, created_at, updated_at",
    )
    .bind(d.code)
    .bind(d.name)
    .bind(d.kind)
    .bind(d.address)
    .bind(d.phone)
    .fetch_one(conn)
    .await
}

/// Valeurs finales (déjà fusionnées avec l'existant par le service).
pub async fn update(conn: &mut PgConnection, d: &Depot) -> Result<Depot, sqlx::Error> {
    sqlx::query_as::<_, Depot>(
        "UPDATE depots SET code = $2, name = $3, kind = $4, address = $5, phone = $6, is_active = $7 \
         WHERE id = $1 \
         RETURNING id, code, name, kind, address, phone, is_active, created_at, updated_at",
    )
    .bind(d.id)
    .bind(&d.code)
    .bind(&d.name)
    .bind(&d.kind)
    .bind(&d.address)
    .bind(&d.phone)
    .bind(d.is_active)
    .fetch_one(conn)
    .await
}
