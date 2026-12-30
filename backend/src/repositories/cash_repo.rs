use rust_decimal::Decimal;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::models::cash::{CashMovement, CashSession, CashTotal};

pub async fn insert_session(
    conn: &mut PgConnection,
    depot_id: Uuid,
    user_id: Uuid,
    opening_float: Decimal,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO cash_sessions (depot_id, user_id, opening_float) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(depot_id)
    .bind(user_id)
    .bind(opening_float)
    .fetch_one(conn)
    .await
}

pub async fn find(conn: &mut PgConnection, id: Uuid) -> Result<Option<CashSession>, sqlx::Error> {
    sqlx::query_as::<_, CashSession>(
        "SELECT id, depot_id, user_id, status, opening_float, opened_at, closed_at, closed_by, \
                expected_cash, counted_cash, difference, closing_note, updated_at \
         FROM cash_sessions WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

/// Verrou de session (`FOR UPDATE`) : sérialise ventes, mouvements et clôture.
pub async fn lock(conn: &mut PgConnection, id: Uuid) -> Result<Option<CashSession>, sqlx::Error> {
    sqlx::query_as::<_, CashSession>(
        "SELECT id, depot_id, user_id, status, opening_float, opened_at, closed_at, closed_by, \
                expected_cash, counted_cash, difference, closing_note, updated_at \
         FROM cash_sessions WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

/// Session ouverte de l'utilisateur dans ce dépôt, verrouillée.
pub async fn lock_open_for(
    conn: &mut PgConnection,
    user_id: Uuid,
    depot_id: Uuid,
) -> Result<Option<CashSession>, sqlx::Error> {
    sqlx::query_as::<_, CashSession>(
        "SELECT id, depot_id, user_id, status, opening_float, opened_at, closed_at, closed_by, \
                expected_cash, counted_cash, difference, closing_note, updated_at \
         FROM cash_sessions WHERE user_id = $1 AND depot_id = $2 AND status = 'open' FOR UPDATE",
    )
    .bind(user_id)
    .bind(depot_id)
    .fetch_optional(conn)
    .await
}

pub async fn open_for_user(db: &PgPool, user_id: Uuid) -> Result<Option<CashSession>, sqlx::Error> {
    sqlx::query_as::<_, CashSession>(
        "SELECT id, depot_id, user_id, status, opening_float, opened_at, closed_at, closed_by, \
                expected_cash, counted_cash, difference, closing_note, updated_at \
         FROM cash_sessions WHERE user_id = $1 AND status = 'open'",
    )
    .bind(user_id)
    .fetch_optional(db)
    .await
}

pub async fn list(
    db: &PgPool,
    depot_id: Uuid,
    user_id: Option<Uuid>,
    status: Option<&str>,
    limit: i64,
    offset: i64,
) -> Result<Vec<CashSession>, sqlx::Error> {
    sqlx::query_as::<_, CashSession>(
        "SELECT id, depot_id, user_id, status, opening_float, opened_at, closed_at, closed_by, \
                expected_cash, counted_cash, difference, closing_note, updated_at \
         FROM cash_sessions \
         WHERE depot_id = $1 AND ($2::uuid IS NULL OR user_id = $2) AND ($3::text IS NULL OR status = $3) \
         ORDER BY opened_at DESC, id DESC LIMIT $4 OFFSET $5",
    )
    .bind(depot_id)
    .bind(user_id)
    .bind(status)
    .bind(limit)
    .bind(offset)
    .fetch_all(db)
    .await
}

pub async fn balance(conn: &mut PgConnection, session_id: Uuid) -> Result<Decimal, sqlx::Error> {
    sqlx::query_scalar("SELECT COALESCE(sum(amount), 0) FROM cash_movements WHERE session_id = $1")
        .bind(session_id)
        .fetch_one(conn)
        .await
}

/// Journal paginé d'une session, plus récent d'abord (`id` croissant = ordre d'écriture).
pub async fn movements_page(
    db: &PgPool,
    session_id: Uuid,
    limit: i64,
    offset: i64,
) -> Result<Vec<CashMovement>, sqlx::Error> {
    sqlx::query_as::<_, CashMovement>(
        "SELECT id, session_id, depot_id, movement_type, amount, reference_type, reference_id, \
                user_id, reason, created_at \
         FROM cash_movements WHERE session_id = $1 ORDER BY id DESC LIMIT $2 OFFSET $3",
    )
    .bind(session_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(db)
    .await
}

/// Totaux (nombre, somme) par type de mouvement, sur toute la session.
pub async fn totals(
    conn: &mut PgConnection,
    session_id: Uuid,
) -> Result<Vec<CashTotal>, sqlx::Error> {
    sqlx::query_as::<_, CashTotal>(
        "SELECT movement_type, count(*) AS count, COALESCE(sum(amount), 0) AS total \
         FROM cash_movements WHERE session_id = $1 GROUP BY movement_type",
    )
    .bind(session_id)
    .fetch_all(conn)
    .await
}

pub struct NewCashMovement<'a> {
    pub session_id: Uuid,
    pub depot_id: Uuid,
    pub movement_type: &'a str,
    pub amount: Decimal,
    pub reference_type: Option<&'a str>,
    pub reference_id: Option<&'a str>,
    pub user_id: Uuid,
    pub reason: Option<&'a str>,
}

pub async fn insert_movement(
    conn: &mut PgConnection,
    m: NewCashMovement<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO cash_movements (session_id, depot_id, movement_type, amount, reference_type, \
                reference_id, user_id, reason) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(m.session_id)
    .bind(m.depot_id)
    .bind(m.movement_type)
    .bind(m.amount)
    .bind(m.reference_type)
    .bind(m.reference_id)
    .bind(m.user_id)
    .bind(m.reason)
    .execute(conn)
    .await
    .map(|_| ())
}

pub async fn close(
    conn: &mut PgConnection,
    id: Uuid,
    closed_by: Uuid,
    expected: Decimal,
    counted: Decimal,
    note: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE cash_sessions SET status = 'closed', closed_at = now(), closed_by = $2, \
                expected_cash = $3, counted_cash = $4, difference = $4 - $3, closing_note = $5 \
         WHERE id = $1",
    )
    .bind(id)
    .bind(closed_by)
    .bind(expected)
    .bind(counted)
    .bind(note)
    .execute(conn)
    .await
    .map(|_| ())
}
