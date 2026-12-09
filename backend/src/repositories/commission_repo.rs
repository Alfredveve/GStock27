use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::models::commission::{CommissionPayout, CommissionRate, MarginEvent};

// ------------------------------------ Calendrier ------------------------------------

/// Date du jour dans le fuseau métier.
pub async fn local_today(conn: &mut PgConnection, tz: &str) -> Result<NaiveDate, sqlx::Error> {
    sqlx::query_scalar("SELECT (now() AT TIME ZONE $1)::date")
        .bind(tz)
        .fetch_one(conn)
        .await
}

/// Bornes UTC `[début, fin[` du mois commençant le `first` (fuseau métier).
pub async fn month_bounds(
    conn: &mut PgConnection,
    tz: &str,
    first: NaiveDate,
) -> Result<(DateTime<Utc>, DateTime<Utc>), sqlx::Error> {
    sqlx::query_as(
        "SELECT ($1::date)::timestamp AT TIME ZONE $2, \
                ($1::date + interval '1 month')::timestamp AT TIME ZONE $2",
    )
    .bind(first)
    .bind(tz)
    .fetch_one(conn)
    .await
}

// ------------------------------------ Taux ------------------------------------

/// Un taux par jour d'effet : redéfinir le même jour remplace.
pub async fn upsert_rate(
    conn: &mut PgConnection,
    user_id: Uuid,
    rate: Decimal,
    effective_from: NaiveDate,
    set_by: Uuid,
) -> Result<Option<Decimal>, sqlx::Error> {
    let previous: Option<Decimal> = sqlx::query_scalar(
        "SELECT rate FROM seller_commission_rates WHERE user_id = $1 AND effective_from = $2",
    )
    .bind(user_id)
    .bind(effective_from)
    .fetch_optional(&mut *conn)
    .await?;
    sqlx::query(
        "INSERT INTO seller_commission_rates (user_id, rate, effective_from, set_by) \
         VALUES ($1, $2, $3, $4) \
         ON CONFLICT (user_id, effective_from) \
         DO UPDATE SET rate = EXCLUDED.rate, set_by = EXCLUDED.set_by, created_at = now()",
    )
    .bind(user_id)
    .bind(rate)
    .bind(effective_from)
    .bind(set_by)
    .execute(conn)
    .await?;
    Ok(previous)
}

pub async fn rates(
    conn: &mut PgConnection,
    user_id: Uuid,
) -> Result<Vec<CommissionRate>, sqlx::Error> {
    sqlx::query_as::<_, CommissionRate>(
        "SELECT r.id, r.user_id, r.rate, r.effective_from, r.set_by, u.full_name AS set_by_name, \
                r.created_at \
         FROM seller_commission_rates r JOIN users u ON u.id = r.set_by \
         WHERE r.user_id = $1 ORDER BY r.effective_from DESC",
    )
    .bind(user_id)
    .fetch_all(conn)
    .await
}

/// Taux en vigueur aujourd'hui (fuseau métier) par vendeur.
pub async fn current_rates(
    conn: &mut PgConnection,
    tz: &str,
    sellers: &[Uuid],
) -> Result<Vec<(Uuid, Decimal)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT DISTINCT ON (user_id) user_id, rate FROM seller_commission_rates \
         WHERE user_id = ANY($1) AND effective_from <= (now() AT TIME ZONE $2)::date \
         ORDER BY user_id, effective_from DESC",
    )
    .bind(sellers)
    .bind(tz)
    .fetch_all(conn)
    .await
}

// ------------------------------------ Marge ------------------------------------

/// Événements de marge d'un dépôt sur `[from, to[` (`from` absent = depuis toujours), d'un
/// vendeur ou de tous : ventes (validées ou annulées depuis) à leur date, annulations et
/// retours à la leur ; taux = celui en vigueur à la date locale de la vente d'origine.
pub async fn events(
    conn: &mut PgConnection,
    depot_id: Uuid,
    seller_id: Option<Uuid>,
    tz: &str,
    from: Option<DateTime<Utc>>,
    to: DateTime<Utc>,
) -> Result<Vec<MarginEvent>, sqlx::Error> {
    sqlx::query_as::<_, MarginEvent>(
        "WITH ev AS ( \
           SELECT s.seller_id, 'sale' AS kind, s.created_at AS at, s.id AS sale_id, \
                  s.number AS sale_number, s.number AS document_number, \
                  s.total - s.cost_total AS margin, s.created_at AS sold_at \
           FROM sales s \
           WHERE s.depot_id = $1 AND ($2::uuid IS NULL OR s.seller_id = $2) \
             AND ($4::timestamptz IS NULL OR s.created_at >= $4) AND s.created_at < $5 \
           UNION ALL \
           SELECT s.seller_id, 'cancel', s.cancelled_at, s.id, s.number, s.number, \
                  -(s.total - s.cost_total), s.created_at \
           FROM sales s \
           WHERE s.depot_id = $1 AND s.status = 'cancelled' \
             AND ($2::uuid IS NULL OR s.seller_id = $2) \
             AND ($4::timestamptz IS NULL OR s.cancelled_at >= $4) AND s.cancelled_at < $5 \
           UNION ALL \
           SELECT s.seller_id, 'return', r.created_at, s.id, s.number, r.number, \
                  -r.refund_total + (SELECT COALESCE(sum(rl.cost_amount), 0) \
                                     FROM sale_return_lines rl \
                                     WHERE rl.return_id = r.id AND rl.restocked), \
                  s.created_at \
           FROM sale_returns r JOIN sales s ON s.id = r.sale_id \
           WHERE r.depot_id = $1 AND ($2::uuid IS NULL OR s.seller_id = $2) \
             AND ($4::timestamptz IS NULL OR r.created_at >= $4) AND r.created_at < $5 \
         ) \
         SELECT ev.seller_id, ev.kind, ev.at, ev.sale_id, ev.sale_number, ev.document_number, \
                ev.margin, \
                COALESCE((SELECT c.rate FROM seller_commission_rates c \
                          WHERE c.user_id = ev.seller_id \
                            AND c.effective_from <= (ev.sold_at AT TIME ZONE $3)::date \
                          ORDER BY c.effective_from DESC LIMIT 1), 0) AS rate \
         FROM ev ORDER BY ev.at, ev.document_number, ev.kind",
    )
    .bind(depot_id)
    .bind(seller_id)
    .bind(tz)
    .bind(from)
    .bind(to)
    .fetch_all(conn)
    .await
}

/// Σ (marge × taux) par vendeur pour tous les événements antérieurs à `to` (diviser par 100
/// côté Rust pour rester exact).
pub async fn weighted_margin_before(
    conn: &mut PgConnection,
    depot_id: Uuid,
    seller_id: Option<Uuid>,
    tz: &str,
    to: DateTime<Utc>,
) -> Result<Vec<(Uuid, Decimal)>, sqlx::Error> {
    Ok(events(conn, depot_id, seller_id, tz, None, to)
        .await?
        .into_iter()
        .fold(Vec::<(Uuid, Decimal)>::new(), |mut acc, e| {
            let w = e.margin * e.rate;
            match acc.iter_mut().find(|(s, _)| *s == e.seller_id) {
                Some((_, t)) => *t += w,
                None => acc.push((e.seller_id, w)),
            }
            acc
        }))
}

// ------------------------------------ Versements ------------------------------------

/// Σ des versements des mois antérieurs à `before` et dernier mois versé, par vendeur.
pub async fn payouts_summary(
    conn: &mut PgConnection,
    depot_id: Uuid,
    seller_id: Option<Uuid>,
    before: NaiveDate,
) -> Result<Vec<(Uuid, Decimal, NaiveDate)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT seller_id, COALESCE(sum(amount) FILTER (WHERE period < $3), 0), max(period) \
         FROM commission_payouts \
         WHERE depot_id = $1 AND ($2::uuid IS NULL OR seller_id = $2) GROUP BY seller_id",
    )
    .bind(depot_id)
    .bind(seller_id)
    .bind(before)
    .fetch_all(conn)
    .await
}

/// Verrou transactionnel (dépôt, vendeur) : versements sérialisés.
pub async fn lock_seller(
    conn: &mut PgConnection,
    depot_id: Uuid,
    seller_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1::text || ':' || $2::text, 0))")
        .bind(depot_id)
        .bind(seller_id)
        .execute(conn)
        .await
        .map(|_| ())
}

pub struct NewPayout<'a> {
    pub id: Uuid,
    pub depot_id: Uuid,
    pub seller_id: Uuid,
    pub period: NaiveDate,
    pub amount: Decimal,
    pub due_before: Decimal,
    pub user_id: Uuid,
    pub cash_session_id: Uuid,
    pub notes: Option<&'a str>,
}

pub async fn insert_payout(conn: &mut PgConnection, p: NewPayout<'_>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO commission_payouts (id, depot_id, seller_id, period, amount, due_before, \
                user_id, cash_session_id, notes) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(p.id)
    .bind(p.depot_id)
    .bind(p.seller_id)
    .bind(p.period)
    .bind(p.amount)
    .bind(p.due_before)
    .bind(p.user_id)
    .bind(p.cash_session_id)
    .bind(p.notes)
    .execute(conn)
    .await
    .map(|_| ())
}

/// Versements d'un mois (un par vendeur au plus).
pub async fn payouts_for_period(
    conn: &mut PgConnection,
    depot_id: Uuid,
    seller_id: Option<Uuid>,
    period: NaiveDate,
) -> Result<Vec<CommissionPayout>, sqlx::Error> {
    sqlx::query_as::<_, CommissionPayout>(
        "SELECT p.id, p.depot_id, p.seller_id, p.period, p.amount, p.due_before, p.user_id, \
                u.full_name AS user_name, p.notes, p.created_at \
         FROM commission_payouts p JOIN users u ON u.id = p.user_id \
         WHERE p.depot_id = $1 AND ($2::uuid IS NULL OR p.seller_id = $2) AND p.period = $3",
    )
    .bind(depot_id)
    .bind(seller_id)
    .bind(period)
    .fetch_all(conn)
    .await
}

pub async fn user_names(
    conn: &mut PgConnection,
    ids: &[Uuid],
) -> Result<Vec<(Uuid, String)>, sqlx::Error> {
    sqlx::query_as("SELECT id, full_name FROM users WHERE id = ANY($1)")
        .bind(ids)
        .fetch_all(conn)
        .await
}
