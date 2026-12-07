//! Requêtes d'agrégation (ventes `completed` uniquement, sauf compteur d'annulations).
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::models::report::{
    CountAmount, MethodTotal, ReportRow, SalesTotals, StockTotals, TopProduct,
};

pub async fn timezone_exists(db: &PgPool, tz: &str) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM pg_timezone_names WHERE name = $1)")
        .bind(tz)
        .fetch_one(db)
        .await
}

/// Début du jour courant dans le fuseau `tz`.
pub async fn day_start(db: &PgPool, tz: &str) -> Result<DateTime<Utc>, sqlx::Error> {
    sqlx::query_scalar("SELECT date_trunc('day', now() AT TIME ZONE $1) AT TIME ZONE $1")
        .bind(tz)
        .fetch_one(db)
        .await
}

pub async fn sales_totals(
    db: &PgPool,
    depot_id: Uuid,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
) -> Result<SalesTotals, sqlx::Error> {
    sqlx::query_as::<_, SalesTotals>(
        "SELECT count(*) FILTER (WHERE status = 'completed') AS sales_count, \
                count(*) FILTER (WHERE status = 'cancelled') AS cancelled_count, \
                COALESCE(sum(total) FILTER (WHERE status = 'completed'), 0) AS revenue, \
                COALESCE(sum(cost_total) FILTER (WHERE status = 'completed'), 0) AS cost, \
                COALESCE(sum(discount_total) FILTER (WHERE status = 'completed'), 0) AS discount_total, \
                COALESCE(sum(deposit_total) FILTER (WHERE status = 'completed'), 0) AS deposit_total, \
                COALESCE(sum(change_due) FILTER (WHERE status = 'completed'), 0) AS change_total \
         FROM sales WHERE depot_id = $1 AND created_at >= $2 AND created_at < $3",
    )
    .bind(depot_id)
    .bind(from)
    .bind(to)
    .fetch_one(db)
    .await
}

pub async fn payments_by_method(
    db: &PgPool,
    depot_id: Uuid,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
) -> Result<Vec<MethodTotal>, sqlx::Error> {
    sqlx::query_as::<_, MethodTotal>(
        "SELECT p.method, sum(p.amount) AS amount \
         FROM sale_payments p JOIN sales s ON s.id = p.sale_id \
         WHERE s.depot_id = $1 AND s.status = 'completed' \
           AND s.created_at >= $2 AND s.created_at < $3 \
         GROUP BY p.method ORDER BY p.method",
    )
    .bind(depot_id)
    .bind(from)
    .bind(to)
    .fetch_all(db)
    .await
}

pub async fn purchases_totals(
    db: &PgPool,
    depot_id: Uuid,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
) -> Result<CountAmount, sqlx::Error> {
    sqlx::query_as::<_, CountAmount>(
        "SELECT count(*) AS count, COALESCE(sum(total), 0) AS amount \
         FROM purchases WHERE depot_id = $1 AND created_at >= $2 AND created_at < $3",
    )
    .bind(depot_id)
    .bind(from)
    .bind(to)
    .fetch_one(db)
    .await
}

pub async fn stock_totals(db: &PgPool, depot_id: Uuid) -> Result<StockTotals, sqlx::Error> {
    sqlx::query_as::<_, StockTotals>(
        "SELECT COALESCE(sum(stock_value), 0) AS stock_value, \
                count(*) FILTER (WHERE quantity_base > 0) AS products_in_stock, \
                count(*) FILTER (WHERE min_quantity_base IS NOT NULL \
                                   AND quantity_base <= min_quantity_base) AS low_stock_count \
         FROM stock_items WHERE depot_id = $1",
    )
    .bind(depot_id)
    .fetch_one(db)
    .await
}

/// Sessions ouvertes du dépôt et espèces attendues (Σ mouvements).
pub async fn open_cash(db: &PgPool, depot_id: Uuid) -> Result<CountAmount, sqlx::Error> {
    sqlx::query_as::<_, CountAmount>(
        "SELECT (SELECT count(*) FROM cash_sessions WHERE depot_id = $1 AND status = 'open') AS count, \
                (SELECT COALESCE(sum(m.amount), 0) FROM cash_movements m \
                 JOIN cash_sessions s ON s.id = m.session_id \
                 WHERE s.depot_id = $1 AND s.status = 'open') AS amount",
    )
    .bind(depot_id)
    .fetch_one(db)
    .await
}

/// Créances clients (soldes > 0), tous dépôts.
pub async fn receivables(db: &PgPool) -> Result<CountAmount, sqlx::Error> {
    sqlx::query_as::<_, CountAmount>(
        "SELECT count(*) AS count, COALESCE(sum(balance), 0) AS amount \
         FROM customers WHERE balance > 0",
    )
    .fetch_one(db)
    .await
}

/// Dettes fournisseurs (soldes > 0), tous dépôts.
pub async fn payables(db: &PgPool) -> Result<CountAmount, sqlx::Error> {
    sqlx::query_as::<_, CountAmount>(
        "SELECT count(*) AS count, COALESCE(sum(balance), 0) AS amount \
         FROM suppliers WHERE balance > 0",
    )
    .fetch_one(db)
    .await
}

/// Vides du dépôt : (quantité totale, valeur de consigne).
pub async fn empties_value(db: &PgPool, depot_id: Uuid) -> Result<CountAmount, sqlx::Error> {
    sqlx::query_as::<_, CountAmount>(
        "SELECT COALESCE(sum(s.quantity), 0)::bigint AS count, \
                COALESCE(sum(s.quantity * c.deposit_price), 0) AS amount \
         FROM container_stock s JOIN containers c ON c.id = s.container_id \
         WHERE s.depot_id = $1",
    )
    .bind(depot_id)
    .fetch_one(db)
    .await
}

/// Emballages détenus par les clients, tous dépôts : (quantité, valeur de consigne).
pub async fn customer_containers_value(db: &PgPool) -> Result<CountAmount, sqlx::Error> {
    sqlx::query_as::<_, CountAmount>(
        "SELECT COALESCE(sum(b.quantity), 0)::bigint AS count, \
                COALESCE(sum(b.quantity * c.deposit_price), 0) AS amount \
         FROM customer_containers b JOIN containers c ON c.id = b.container_id",
    )
    .fetch_one(db)
    .await
}

pub async fn top_products(
    db: &PgPool,
    depot_id: Uuid,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
    limit: i64,
) -> Result<Vec<TopProduct>, sqlx::Error> {
    sqlx::query_as::<_, TopProduct>(
        "SELECT l.product_id, p.sku, p.name, sum(l.quantity_base)::bigint AS quantity_base, \
                sum(l.line_total) AS revenue, sum(l.cost_amount) AS cost \
         FROM sale_lines l \
         JOIN sales s ON s.id = l.sale_id \
         JOIN products p ON p.id = l.product_id \
         WHERE s.depot_id = $1 AND s.status = 'completed' \
           AND s.created_at >= $2 AND s.created_at < $3 \
         GROUP BY l.product_id, p.sku, p.name \
         ORDER BY revenue DESC, p.sku LIMIT $4",
    )
    .bind(depot_id)
    .bind(from)
    .bind(to)
    .bind(limit)
    .fetch_all(db)
    .await
}

// ------------------------------- Rapport des ventes -------------------------------

pub async fn sales_by_day(
    db: &PgPool,
    depot_id: Uuid,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
    tz: &str,
) -> Result<Vec<ReportRow>, sqlx::Error> {
    sqlx::query_as::<_, ReportRow>(
        "SELECT to_char((created_at AT TIME ZONE $4)::date, 'YYYY-MM-DD') AS key, \
                to_char((created_at AT TIME ZONE $4)::date, 'YYYY-MM-DD') AS label, \
                count(*) AS sales_count, NULL::bigint AS quantity_base, \
                sum(total) AS revenue, sum(cost_total) AS cost \
         FROM sales \
         WHERE depot_id = $1 AND status = 'completed' AND created_at >= $2 AND created_at < $3 \
         GROUP BY 1, 2 ORDER BY 1",
    )
    .bind(depot_id)
    .bind(from)
    .bind(to)
    .bind(tz)
    .fetch_all(db)
    .await
}

pub async fn sales_by_product(
    db: &PgPool,
    depot_id: Uuid,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
) -> Result<Vec<ReportRow>, sqlx::Error> {
    sqlx::query_as::<_, ReportRow>(
        "SELECT l.product_id::text AS key, p.sku || ' - ' || p.name AS label, \
                count(DISTINCT s.id) AS sales_count, sum(l.quantity_base)::bigint AS quantity_base, \
                sum(l.line_total) AS revenue, sum(l.cost_amount) AS cost \
         FROM sale_lines l \
         JOIN sales s ON s.id = l.sale_id \
         JOIN products p ON p.id = l.product_id \
         WHERE s.depot_id = $1 AND s.status = 'completed' \
           AND s.created_at >= $2 AND s.created_at < $3 \
         GROUP BY l.product_id, p.sku, p.name ORDER BY revenue DESC, p.sku",
    )
    .bind(depot_id)
    .bind(from)
    .bind(to)
    .fetch_all(db)
    .await
}

pub async fn sales_by_seller(
    db: &PgPool,
    depot_id: Uuid,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
) -> Result<Vec<ReportRow>, sqlx::Error> {
    sqlx::query_as::<_, ReportRow>(
        "SELECT s.seller_id::text AS key, u.full_name AS label, \
                count(*) AS sales_count, NULL::bigint AS quantity_base, \
                sum(s.total) AS revenue, sum(s.cost_total) AS cost \
         FROM sales s JOIN users u ON u.id = s.seller_id \
         WHERE s.depot_id = $1 AND s.status = 'completed' \
           AND s.created_at >= $2 AND s.created_at < $3 \
         GROUP BY s.seller_id, u.full_name ORDER BY revenue DESC, u.full_name",
    )
    .bind(depot_id)
    .bind(from)
    .bind(to)
    .fetch_all(db)
    .await
}
