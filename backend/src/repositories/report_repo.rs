//! Requêtes d'agrégation (ventes `completed` uniquement, sauf compteur d'annulations).
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::models::report::{
    CountAmount, MethodTotal, ReportRow, ReturnTotals, SalesTotals, StockTotals, TodoCounts,
    TopProduct,
};

/// Noms des fuseaux connus du serveur. Coûteux (lecture de la base tz à chaque appel) :
/// à mettre en cache côté service.
pub async fn timezone_names(db: &PgPool) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT name FROM pg_timezone_names")
        .fetch_all(db)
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

/// Retours de la période (à leur date) : nombre, remboursé, coût remis en stock.
pub async fn returns_totals(
    db: &PgPool,
    depot_id: Uuid,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
) -> Result<ReturnTotals, sqlx::Error> {
    sqlx::query_as::<_, ReturnTotals>(
        "SELECT count(*) AS returns_count, COALESCE(sum(r.refund_total), 0) AS refund_total, \
                COALESCE(sum((SELECT COALESCE(sum(rl.cost_amount), 0) FROM sale_return_lines rl WHERE rl.return_id = r.id AND rl.restocked)), 0) AS restocked_cost \
         FROM sale_returns r WHERE r.depot_id = $1 AND r.created_at >= $2 AND r.created_at < $3",
    )
    .bind(depot_id)
    .bind(from)
    .bind(to)
    .fetch_one(db)
    .await
}

/// Remboursements de la période par mode (`cash`, `credit`, `other`).
pub async fn refunds_by_method(
    db: &PgPool,
    depot_id: Uuid,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
) -> Result<Vec<MethodTotal>, sqlx::Error> {
    sqlx::query_as::<_, MethodTotal>(
        "SELECT refund_method AS method, sum(refund_total) AS amount FROM sale_returns \
         WHERE depot_id = $1 AND created_at >= $2 AND created_at < $3 AND refund_total > 0 \
         GROUP BY refund_method ORDER BY refund_method",
    )
    .bind(depot_id)
    .bind(from)
    .bind(to)
    .fetch_all(db)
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
                                   AND quantity_base <= min_quantity_base) AS low_stock_count, \
                count(*) FILTER (WHERE quantity_base < 0 OR EXISTS (SELECT 1 FROM stock_balances b \
                    WHERE b.depot_id = si.depot_id AND b.product_id = si.product_id \
                      AND b.quantity < 0)) AS to_regularize \
         FROM stock_items si WHERE depot_id = $1",
    )
    .bind(depot_id)
    .fetch_one(db)
    .await
}

/// Actions en attente. `admin` : comptes et demandes de mot de passe (tous dépôts), sinon 0.
/// Échéances de devis calculées au jour du fuseau `tz`.
pub async fn todo_counts(
    db: &PgPool,
    depot_id: Uuid,
    tz: &str,
    admin: bool,
) -> Result<TodoCounts, sqlx::Error> {
    sqlx::query_as::<_, TodoCounts>(
        "SELECT \
            (SELECT count(*) FROM quotes WHERE depot_id = $1 AND status = 'open' \
                AND valid_until BETWEEN (now() AT TIME ZONE $2)::date \
                                    AND (now() AT TIME ZONE $2)::date + 7) AS quotes_expiring, \
            (SELECT count(*) FROM purchase_orders WHERE depot_id = $1 \
                AND status IN ('open', 'partially_received')) AS purchase_orders_open, \
            (SELECT count(*) FROM inventories WHERE depot_id = $1 AND status = 'open') AS inventories_open, \
            CASE WHEN $3 THEN (SELECT count(*) FROM password_reset_requests WHERE status = 'open') ELSE 0 END \
                AS password_requests, \
            CASE WHEN $3 THEN (SELECT count(*) FROM users WHERE pending_approval) ELSE 0 END \
                AS pending_accounts",
    )
    .bind(depot_id)
    .bind(tz)
    .bind(admin)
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
        "SELECT x.product_id, p.sku, p.name, sum(x.qty)::bigint AS quantity_base, \
                sum(x.revenue) AS revenue, sum(x.cost) AS cost, sum(x.returns) AS returns \
         FROM ( \
           SELECT l.product_id, l.quantity_base AS qty, l.line_total AS revenue, l.cost_amount AS cost, \
                  0::numeric AS returns \
           FROM sale_lines l JOIN sales s ON s.id = l.sale_id \
           WHERE s.depot_id = $1 AND s.status = 'completed' AND s.created_at >= $2 AND s.created_at < $3 \
           UNION ALL \
           SELECT rl.product_id, -rl.quantity_base, -rl.refund_amount, \
                  CASE WHEN rl.restocked THEN -rl.cost_amount ELSE 0 END, rl.refund_amount \
           FROM sale_return_lines rl JOIN sale_returns r ON r.id = rl.return_id \
           WHERE r.depot_id = $1 AND r.created_at >= $2 AND r.created_at < $3 \
         ) x JOIN products p ON p.id = x.product_id \
         GROUP BY x.product_id, p.sku, p.name \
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
// Ventes validées de la période moins les retours de la période (à leur date) : CA net des
// remboursements, coût net des seuls articles remis en stock (le reste est une perte).

pub async fn sales_by_day(
    db: &PgPool,
    depot_id: Uuid,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
    tz: &str,
) -> Result<Vec<ReportRow>, sqlx::Error> {
    sqlx::query_as::<_, ReportRow>(
        "SELECT key, key AS label, sum(n)::bigint AS sales_count, NULL::bigint AS quantity_base, \
                sum(revenue) AS revenue, sum(cost) AS cost, sum(returns) AS returns \
         FROM ( \
           SELECT to_char((created_at AT TIME ZONE $4)::date, 'YYYY-MM-DD') AS key, 1 AS n, \
                  total AS revenue, cost_total AS cost, 0::numeric AS returns \
           FROM sales \
           WHERE depot_id = $1 AND status = 'completed' AND created_at >= $2 AND created_at < $3 \
           UNION ALL \
           SELECT to_char((r.created_at AT TIME ZONE $4)::date, 'YYYY-MM-DD'), 0, -r.refund_total, \
                  -(SELECT COALESCE(sum(rl.cost_amount), 0) FROM sale_return_lines rl WHERE rl.return_id = r.id AND rl.restocked), r.refund_total \
           FROM sale_returns r WHERE r.depot_id = $1 AND r.created_at >= $2 AND r.created_at < $3 \
         ) x GROUP BY key ORDER BY key",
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
        "SELECT x.product_id::text AS key, p.sku || ' - ' || p.name AS label, \
                count(DISTINCT x.sale_id) FILTER (WHERE x.is_sale) AS sales_count, \
                sum(x.qty)::bigint AS quantity_base, sum(x.revenue) AS revenue, sum(x.cost) AS cost, \
                sum(x.returns) AS returns \
         FROM ( \
           SELECT l.product_id, l.sale_id, true AS is_sale, l.quantity_base AS qty, \
                  l.line_total AS revenue, l.cost_amount AS cost, 0::numeric AS returns \
           FROM sale_lines l JOIN sales s ON s.id = l.sale_id \
           WHERE s.depot_id = $1 AND s.status = 'completed' AND s.created_at >= $2 AND s.created_at < $3 \
           UNION ALL \
           SELECT rl.product_id, r.sale_id, false, -rl.quantity_base, -rl.refund_amount, \
                  CASE WHEN rl.restocked THEN -rl.cost_amount ELSE 0 END, rl.refund_amount \
           FROM sale_return_lines rl JOIN sale_returns r ON r.id = rl.return_id \
           WHERE r.depot_id = $1 AND r.created_at >= $2 AND r.created_at < $3 \
         ) x JOIN products p ON p.id = x.product_id \
         GROUP BY x.product_id, p.sku, p.name ORDER BY revenue DESC, p.sku",
    )
    .bind(depot_id)
    .bind(from)
    .bind(to)
    .fetch_all(db)
    .await
}

/// Retours imputés au vendeur de la vente d'origine.
pub async fn sales_by_seller(
    db: &PgPool,
    depot_id: Uuid,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
) -> Result<Vec<ReportRow>, sqlx::Error> {
    sqlx::query_as::<_, ReportRow>(
        "SELECT x.seller_id::text AS key, u.full_name AS label, sum(x.n)::bigint AS sales_count, \
                NULL::bigint AS quantity_base, sum(x.revenue) AS revenue, sum(x.cost) AS cost, \
                sum(x.returns) AS returns \
         FROM ( \
           SELECT s.seller_id, 1 AS n, s.total AS revenue, s.cost_total AS cost, 0::numeric AS returns \
           FROM sales s \
           WHERE s.depot_id = $1 AND s.status = 'completed' AND s.created_at >= $2 AND s.created_at < $3 \
           UNION ALL \
           SELECT s.seller_id, 0, -r.refund_total, -(SELECT COALESCE(sum(rl.cost_amount), 0) FROM sale_return_lines rl WHERE rl.return_id = r.id AND rl.restocked), r.refund_total \
           FROM sale_returns r JOIN sales s ON s.id = r.sale_id \
           WHERE r.depot_id = $1 AND r.created_at >= $2 AND r.created_at < $3 \
         ) x JOIN users u ON u.id = x.seller_id \
         GROUP BY x.seller_id, u.full_name ORDER BY revenue DESC, u.full_name",
    )
    .bind(depot_id)
    .bind(from)
    .bind(to)
    .fetch_all(db)
    .await
}
