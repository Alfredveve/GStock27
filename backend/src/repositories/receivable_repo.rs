use chrono::NaiveDate;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::models::receivable::LedgerDayRow;

pub async fn current_term(
    conn: &mut PgConnection,
    customer_id: Uuid,
) -> Result<Option<i32>, sqlx::Error> {
    sqlx::query_scalar::<_, i32>("SELECT days FROM customer_payment_terms WHERE customer_id = $1")
        .bind(customer_id)
        .fetch_optional(conn)
        .await
}

/// Pose (`Some`) ou retire (`None`) le délai de paiement du client.
pub async fn set_term(
    conn: &mut PgConnection,
    customer_id: Uuid,
    days: Option<i32>,
) -> Result<(), sqlx::Error> {
    match days {
        Some(d) => {
            sqlx::query(
                "INSERT INTO customer_payment_terms (customer_id, days) VALUES ($1, $2) \
                 ON CONFLICT (customer_id) DO UPDATE SET days = EXCLUDED.days",
            )
            .bind(customer_id)
            .bind(d)
            .execute(conn)
            .await?;
        }
        None => {
            sqlx::query("DELETE FROM customer_payment_terms WHERE customer_id = $1")
                .bind(customer_id)
                .execute(conn)
                .await?;
        }
    }
    Ok(())
}

/// Jour métier courant (fuseau `tz`).
pub async fn today(db: &PgPool, tz: &str) -> Result<NaiveDate, sqlx::Error> {
    sqlx::query_scalar::<_, NaiveDate>("SELECT (now() AT TIME ZONE $1)::date")
        .bind(tz)
        .fetch_one(db)
        .await
}

/// Mouvements du grand livre des clients suivis (délai défini) dont le solde est positif,
/// par ordre chronologique et par client. Le jour est celui du fuseau métier.
pub async fn ledger_rows(db: &PgPool, tz: &str) -> Result<Vec<LedgerDayRow>, sqlx::Error> {
    sqlx::query_as::<_, LedgerDayRow>(
        "SELECT c.id AS customer_id, c.code, c.name, c.balance, t.days AS payment_term_days, \
                l.amount, (l.created_at AT TIME ZONE $1)::date AS day \
         FROM customer_ledger l \
         JOIN customers c ON c.id = l.customer_id \
         JOIN customer_payment_terms t ON t.customer_id = l.customer_id \
         WHERE c.balance > 0 \
         ORDER BY l.customer_id, l.id",
    )
    .bind(tz)
    .fetch_all(db)
    .await
}
