use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::models::stock::{
    ActivityMovement, BalanceRow, Movement, ReplenishmentRow, SoldRow, StockItemRow,
};

/// Crée la ligne `stock_items` si besoin puis la verrouille (`FOR UPDATE`) :
/// toutes les opérations sur (dépôt, produit) sont sérialisées par ce verrou.
/// Renvoie (quantity_base, stock_value).
pub async fn lock_item(
    conn: &mut PgConnection,
    depot_id: Uuid,
    product_id: Uuid,
) -> Result<(i64, Decimal), sqlx::Error> {
    sqlx::query(
        "INSERT INTO stock_items (depot_id, product_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
    )
    .bind(depot_id)
    .bind(product_id)
    .execute(&mut *conn)
    .await?;
    sqlx::query_as(
        "SELECT quantity_base, stock_value FROM stock_items \
         WHERE depot_id = $1 AND product_id = $2 FOR UPDATE",
    )
    .bind(depot_id)
    .bind(product_id)
    .fetch_one(conn)
    .await
}

/// Verrou du stock (comme `lock_item`) : renvoie (quantity_base, seuil d'alerte / réserve).
pub async fn lock_level(
    conn: &mut PgConnection,
    depot_id: Uuid,
    product_id: Uuid,
) -> Result<(i64, Option<i64>), sqlx::Error> {
    sqlx::query(
        "INSERT INTO stock_items (depot_id, product_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
    )
    .bind(depot_id)
    .bind(product_id)
    .execute(&mut *conn)
    .await?;
    sqlx::query_as(
        "SELECT quantity_base, min_quantity_base FROM stock_items \
         WHERE depot_id = $1 AND product_id = $2 FOR UPDATE",
    )
    .bind(depot_id)
    .bind(product_id)
    .fetch_one(conn)
    .await
}

/// Soldes de tous les conditionnements actifs du produit (0 si jamais mouvementés).
pub async fn balances_tx(
    conn: &mut PgConnection,
    depot_id: Uuid,
    product_id: Uuid,
) -> Result<Vec<BalanceRow>, sqlx::Error> {
    sqlx::query_as::<_, BalanceRow>(
        "SELECT pk.product_id, pk.id AS packaging_id, pk.name, pk.units_per_package, pk.is_base, \
                COALESCE(sb.quantity, 0) AS quantity \
         FROM product_packagings pk \
         LEFT JOIN stock_balances sb ON sb.packaging_id = pk.id AND sb.depot_id = $1 \
         WHERE pk.product_id = $2 AND (pk.is_active OR COALESCE(sb.quantity, 0) <> 0) \
         ORDER BY pk.units_per_package, pk.name",
    )
    .bind(depot_id)
    .bind(product_id)
    .fetch_all(conn)
    .await
}

/// Soldes non nuls de plusieurs produits (vue liste).
pub async fn balances_for(
    db: &PgPool,
    depot_id: Uuid,
    product_ids: &[Uuid],
) -> Result<Vec<BalanceRow>, sqlx::Error> {
    sqlx::query_as::<_, BalanceRow>(
        "SELECT sb.product_id, pk.id AS packaging_id, pk.name, pk.units_per_package, pk.is_base, \
                sb.quantity \
         FROM stock_balances sb JOIN product_packagings pk ON pk.id = sb.packaging_id \
         WHERE sb.depot_id = $1 AND sb.product_id = ANY($2) AND sb.quantity <> 0 \
         ORDER BY sb.product_id, pk.units_per_package DESC, pk.name",
    )
    .bind(depot_id)
    .bind(product_ids)
    .fetch_all(db)
    .await
}

/// Applique une variation signée au solde d'un conditionnement.
/// Entrée : upsert. Sortie : UPDATE simple — un `INSERT … ON CONFLICT` évaluerait le
/// `CHECK (quantity >= 0)` sur la ligne proposée (négative) avant de détecter le conflit.
/// Solde inexistant ou insuffisant en sortie → `RowNotFound` / violation CHECK.
pub async fn add_balance(
    conn: &mut PgConnection,
    depot_id: Uuid,
    product_id: Uuid,
    packaging_id: Uuid,
    delta: i64,
) -> Result<(), sqlx::Error> {
    // Un solde peut devenir négatif (vente hors ligne sans stock) : toujours en upsert.
    sqlx::query(
        "INSERT INTO stock_balances (depot_id, product_id, packaging_id, quantity) \
         VALUES ($1, $2, $3, $4) \
         ON CONFLICT (depot_id, packaging_id) \
         DO UPDATE SET quantity = stock_balances.quantity + EXCLUDED.quantity",
    )
    .bind(depot_id)
    .bind(product_id)
    .bind(packaging_id)
    .bind(delta)
    .execute(conn)
    .await
    .map(|_| ())
}

pub async fn set_item_totals(
    conn: &mut PgConnection,
    depot_id: Uuid,
    product_id: Uuid,
    quantity_base: i64,
    stock_value: Decimal,
) -> Result<(), sqlx::Error> {
    // Dernier CUMP connu : tenu à jour tant que le stock est positif (valorise un manque).
    let last_avg = (quantity_base > 0 && !stock_value.is_sign_negative())
        .then(|| stock_value.checked_div(Decimal::from(quantity_base)))
        .flatten();
    sqlx::query(
        "UPDATE stock_items SET quantity_base = $3, stock_value = $4, \
                last_avg_cost = COALESCE($5, last_avg_cost) \
         WHERE depot_id = $1 AND product_id = $2",
    )
    .bind(depot_id)
    .bind(product_id)
    .bind(quantity_base)
    .bind(stock_value)
    .bind(last_avg)
    .execute(conn)
    .await
    .map(|_| ())
}

/// Dernier CUMP connu (par unité de base) d'une ligne déjà verrouillée.
pub async fn last_avg_cost(
    conn: &mut PgConnection,
    depot_id: Uuid,
    product_id: Uuid,
) -> Result<Decimal, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT last_avg_cost FROM stock_items WHERE depot_id = $1 AND product_id = $2",
    )
    .bind(depot_id)
    .bind(product_id)
    .fetch_one(conn)
    .await
}

pub async fn set_threshold(
    conn: &mut PgConnection,
    depot_id: Uuid,
    product_id: Uuid,
    min_quantity_base: Option<i64>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE stock_items SET min_quantity_base = $3 WHERE depot_id = $1 AND product_id = $2",
    )
    .bind(depot_id)
    .bind(product_id)
    .bind(min_quantity_base)
    .execute(conn)
    .await
    .map(|_| ())
}

pub struct NewMovement<'a> {
    pub operation_id: Uuid,
    pub depot_id: Uuid,
    pub product_id: Uuid,
    pub packaging_id: Uuid,
    pub movement_type: &'a str,
    pub quantity: i64,
    pub quantity_base: i64,
    pub value_delta: Decimal,
    pub reference_type: Option<&'a str>,
    pub reference_id: Option<&'a str>,
    pub user_id: Option<Uuid>,
    pub reason: Option<&'a str>,
}

pub async fn insert_movement(
    conn: &mut PgConnection,
    m: NewMovement<'_>,
) -> Result<Movement, sqlx::Error> {
    sqlx::query_as::<_, Movement>(
        "WITH m AS ( \
           INSERT INTO stock_movements (operation_id, depot_id, product_id, packaging_id, movement_type, \
                  quantity, quantity_base, value_delta, reference_type, reference_id, user_id, reason) \
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12) \
           RETURNING id, operation_id, depot_id, product_id, packaging_id, movement_type, quantity, \
                     quantity_base, value_delta, reference_type, reference_id, user_id, reason, created_at) \
         SELECT m.*, p.name AS product_name, k.name AS packaging_name, u.full_name AS user_name \
         FROM m JOIN products p ON p.id = m.product_id \
         JOIN product_packagings k ON k.id = m.packaging_id \
         LEFT JOIN users u ON u.id = m.user_id",
    )
    .bind(m.operation_id)
    .bind(m.depot_id)
    .bind(m.product_id)
    .bind(m.packaging_id)
    .bind(m.movement_type)
    .bind(m.quantity)
    .bind(m.quantity_base)
    .bind(m.value_delta)
    .bind(m.reference_type)
    .bind(m.reference_id)
    .bind(m.user_id)
    .bind(m.reason)
    .fetch_one(conn)
    .await
}

/// Filtres de la liste de stock.
#[derive(Debug, Default)]
pub struct ItemFilter<'a> {
    pub product_id: Option<Uuid>,
    /// Motif `ILIKE` sur le nom ou le SKU.
    pub like: Option<&'a str>,
    /// Sous (ou au) seuil d'alerte.
    pub low_only: bool,
    /// Stock négatif (ventes hors ligne sans stock) : à régulariser.
    pub negative_only: bool,
    /// Tri par date de mise à jour : `desc`, `asc`, ou vide (tri par nom).
    pub updated_order: &'a str,
}

pub async fn list_items(
    db: &PgPool,
    depot_id: Uuid,
    f: ItemFilter<'_>,
    limit: i64,
    offset: i64,
) -> Result<Vec<StockItemRow>, sqlx::Error> {
    sqlx::query_as::<_, StockItemRow>(
        "SELECT si.depot_id, si.product_id, p.sku, p.name, si.quantity_base, si.stock_value, \
                si.min_quantity_base, si.updated_at \
         FROM stock_items si JOIN products p ON p.id = si.product_id \
         WHERE si.depot_id = $1 \
           AND ($2::uuid IS NULL OR si.product_id = $2) \
           AND (NOT $3 OR (si.min_quantity_base IS NOT NULL AND si.quantity_base <= si.min_quantity_base)) \
           AND ($6::text IS NULL OR p.name ILIKE $6 ESCAPE '\\' OR p.sku ILIKE $6 ESCAPE '\\') \
           AND (NOT $7 OR si.quantity_base < 0 OR EXISTS (SELECT 1 FROM stock_balances b \
                WHERE b.depot_id = si.depot_id AND b.product_id = si.product_id AND b.quantity < 0)) \
         ORDER BY CASE WHEN $8::text = 'desc' THEN si.updated_at END DESC NULLS LAST, \
                  CASE WHEN $8::text = 'asc' THEN si.updated_at END ASC NULLS LAST, \
                  p.name, p.id LIMIT $4 OFFSET $5",
    )
    .bind(depot_id)
    .bind(f.product_id)
    .bind(f.low_only)
    .bind(limit)
    .bind(offset)
    .bind(f.like)
    .bind(f.negative_only)
    .bind(f.updated_order)
    .fetch_all(db)
    .await
}

/// Quantités vendues nettes des retours par conditionnement, sur `[from, to[`, pour les produits
/// donnés. Mêmes règles que le tableau de bord : ventes `completed`, retours à leur date.
pub async fn sold_for(
    db: &PgPool,
    depot_id: Uuid,
    product_ids: &[Uuid],
    from: DateTime<Utc>,
    to: DateTime<Utc>,
) -> Result<Vec<SoldRow>, sqlx::Error> {
    sqlx::query_as::<_, SoldRow>(
        "SELECT x.product_id, x.packaging_id, k.name, k.units_per_package, \
                SUM(x.qty)::bigint AS quantity \
         FROM ( \
           SELECT l.product_id, l.packaging_id, l.quantity AS qty \
           FROM sale_lines l JOIN sales s ON s.id = l.sale_id \
           WHERE s.depot_id = $1 AND s.status = 'completed' AND s.created_at >= $3 AND s.created_at < $4 \
             AND l.product_id = ANY($2) \
           UNION ALL \
           SELECT rl.product_id, rl.packaging_id, -rl.quantity \
           FROM sale_return_lines rl JOIN sale_returns r ON r.id = rl.return_id \
           WHERE r.depot_id = $1 AND r.created_at >= $3 AND r.created_at < $4 \
             AND rl.product_id = ANY($2) \
         ) x JOIN product_packagings k ON k.id = x.packaging_id \
         GROUP BY x.product_id, x.packaging_id, k.name, k.units_per_package \
         HAVING SUM(x.qty) <> 0 \
         ORDER BY x.product_id, k.units_per_package DESC, k.name",
    )
    .bind(depot_id)
    .bind(product_ids)
    .bind(from)
    .bind(to)
    .fetch_all(db)
    .await
}

/// Produits du dépôt vendus sur `[from, to[` (ventes `completed` moins retours à leur date),
/// en unité de base, avec leur stock courant. Ne renvoie que les produits à quantité vendue > 0.
pub async fn replenishment_rows(
    db: &PgPool,
    depot_id: Uuid,
    product_id: Option<Uuid>,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
) -> Result<Vec<ReplenishmentRow>, sqlx::Error> {
    sqlx::query_as::<_, ReplenishmentRow>(
        "WITH moves AS ( \
           SELECT l.product_id, l.packaging_id, l.quantity AS qty \
           FROM sale_lines l JOIN sales s ON s.id = l.sale_id \
           WHERE s.depot_id = $1 AND s.status = 'completed' AND s.created_at >= $3 AND s.created_at < $4 \
           UNION ALL \
           SELECT rl.product_id, rl.packaging_id, -rl.quantity \
           FROM sale_return_lines rl JOIN sale_returns r ON r.id = rl.return_id \
           WHERE r.depot_id = $1 AND r.created_at >= $3 AND r.created_at < $4 \
         ), sold AS ( \
           SELECT m.product_id, SUM(m.qty * k.units_per_package)::bigint AS sold_base \
           FROM moves m JOIN product_packagings k ON k.id = m.packaging_id \
           GROUP BY m.product_id \
         ) \
         SELECT si.product_id, p.sku, p.name, si.quantity_base, si.min_quantity_base, sold.sold_base \
         FROM stock_items si \
         JOIN products p ON p.id = si.product_id \
         JOIN sold ON sold.product_id = si.product_id \
         WHERE si.depot_id = $1 AND sold.sold_base > 0 \
           AND ($2::uuid IS NULL OR si.product_id = $2) \
         ORDER BY p.name, p.id",
    )
    .bind(depot_id)
    .bind(product_id)
    .bind(from)
    .bind(to)
    .fetch_all(db)
    .await
}

/// Ligne de stock (dans la transaction courante, après écriture).
pub async fn item_tx(
    conn: &mut PgConnection,
    depot_id: Uuid,
    product_id: Uuid,
) -> Result<StockItemRow, sqlx::Error> {
    sqlx::query_as::<_, StockItemRow>(
        "SELECT si.depot_id, si.product_id, p.sku, p.name, si.quantity_base, si.stock_value, \
                si.min_quantity_base, si.updated_at \
         FROM stock_items si JOIN products p ON p.id = si.product_id \
         WHERE si.depot_id = $1 AND si.product_id = $2",
    )
    .bind(depot_id)
    .bind(product_id)
    .fetch_one(conn)
    .await
}

pub async fn list_movements(
    db: &PgPool,
    depot_id: Uuid,
    product_id: Option<Uuid>,
    limit: i64,
    offset: i64,
) -> Result<Vec<Movement>, sqlx::Error> {
    sqlx::query_as::<_, Movement>(
        "SELECT m.id, m.operation_id, m.depot_id, m.product_id, m.packaging_id, m.movement_type, \
                m.quantity, m.quantity_base, m.value_delta, m.reference_type, m.reference_id, \
                m.user_id, m.reason, m.created_at, p.name AS product_name, \
                k.name AS packaging_name, u.full_name AS user_name \
         FROM stock_movements m \
         JOIN products p ON p.id = m.product_id \
         JOIN product_packagings k ON k.id = m.packaging_id \
         LEFT JOIN users u ON u.id = m.user_id \
         WHERE m.depot_id = $1 AND ($2::uuid IS NULL OR m.product_id = $2) \
         ORDER BY m.id DESC LIMIT $3 OFFSET $4",
    )
    .bind(depot_id)
    .bind(product_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(db)
    .await
}

/// Derniers mouvements des dépôts accessibles : tous si `all_depots` (Admin), sinon ceux de
/// `user_depots`. Dépôts inactifs exclus.
pub async fn recent_activity(
    db: &PgPool,
    user_id: Uuid,
    all_depots: bool,
    limit: i64,
) -> Result<Vec<ActivityMovement>, sqlx::Error> {
    sqlx::query_as::<_, ActivityMovement>(
        "SELECT m.id, m.operation_id, m.depot_id, m.product_id, m.packaging_id, m.movement_type, \
                m.quantity, m.quantity_base, m.value_delta, m.reference_type, m.reference_id, \
                m.user_id, m.reason, m.created_at, p.name AS product_name, \
                k.name AS packaging_name, u.full_name AS user_name, \
                d.code AS depot_code, d.name AS depot_name \
         FROM stock_movements m \
         JOIN depots d ON d.id = m.depot_id AND d.is_active \
         JOIN products p ON p.id = m.product_id \
         JOIN product_packagings k ON k.id = m.packaging_id \
         LEFT JOIN users u ON u.id = m.user_id \
         WHERE $2 OR m.depot_id IN (SELECT depot_id FROM user_depots WHERE user_id = $1) \
         ORDER BY m.id DESC LIMIT $3",
    )
    .bind(user_id)
    .bind(all_depots)
    .bind(limit)
    .fetch_all(db)
    .await
}

/// Conditionnement + infos produit nécessaires aux contrôles d'une ligne de mouvement.
#[derive(Debug, sqlx::FromRow)]
pub struct PackagingInfo {
    pub packaging_id: Uuid,
    pub product_id: Uuid,
    pub units_per_package: i32,
    pub packaging_active: bool,
    pub track_stock: bool,
    pub product_active: bool,
}

pub async fn packaging_infos(
    conn: &mut PgConnection,
    ids: &[Uuid],
) -> Result<Vec<PackagingInfo>, sqlx::Error> {
    sqlx::query_as::<_, PackagingInfo>(
        "SELECT pk.id AS packaging_id, pk.product_id, pk.units_per_package, \
                pk.is_active AS packaging_active, p.track_stock, p.is_active AS product_active \
         FROM product_packagings pk JOIN products p ON p.id = pk.product_id \
         WHERE pk.id = ANY($1)",
    )
    .bind(ids)
    .fetch_all(conn)
    .await
}

pub async fn depot_is_active(
    conn: &mut PgConnection,
    depot_id: Uuid,
) -> Result<Option<bool>, sqlx::Error> {
    sqlx::query_scalar("SELECT is_active FROM depots WHERE id = $1")
        .bind(depot_id)
        .fetch_optional(conn)
        .await
}

/// Total d'un produit sur les dépôts visibles (lignes agrégées, sans détail par dépôt).
#[derive(Debug, sqlx::FromRow)]
pub struct ProductTotalRow {
    pub product_id: Uuid,
    pub sku: String,
    pub name: String,
    pub quantity_base: i64,
    pub stock_value: Decimal,
}

/// Synthèse d'un dépôt visible : valeur de tous ses produits et alertes.
#[derive(Debug, sqlx::FromRow)]
pub struct DepotSummaryRow {
    pub depot_id: Uuid,
    pub depot_code: String,
    pub depot_name: String,
    pub stock_value: Decimal,
    pub products_in_stock: i64,
    pub low_stock_count: i64,
    pub to_regularize: i64,
}

/// Synthèse par dépôt visible (dépôts actifs ; Admin = tous, sinon `user_depots`).
pub async fn depot_summaries(
    db: &PgPool,
    user_id: Uuid,
    all_depots: bool,
) -> Result<Vec<DepotSummaryRow>, sqlx::Error> {
    sqlx::query_as::<_, DepotSummaryRow>(
        "SELECT d.id AS depot_id, d.code AS depot_code, d.name AS depot_name, \
                COALESCE(sum(si.stock_value), 0) AS stock_value, \
                count(si.product_id) FILTER (WHERE si.quantity_base > 0) AS products_in_stock, \
                count(si.product_id) FILTER (WHERE si.min_quantity_base IS NOT NULL \
                                               AND si.quantity_base <= si.min_quantity_base) AS low_stock_count, \
                count(si.product_id) FILTER (WHERE si.quantity_base < 0 OR EXISTS (SELECT 1 FROM stock_balances b \
                    WHERE b.depot_id = si.depot_id AND b.product_id = si.product_id \
                      AND b.quantity < 0)) AS to_regularize \
         FROM depots d LEFT JOIN stock_items si ON si.depot_id = d.id \
         WHERE d.is_active AND ($1 OR d.id IN (SELECT depot_id FROM user_depots WHERE user_id = $2)) \
         GROUP BY d.id, d.code, d.name \
         ORDER BY d.code",
    )
    .bind(all_depots)
    .bind(user_id)
    .fetch_all(db)
    .await
}

/// Solde d'un produit dans un dépôt visible.
#[derive(Debug, sqlx::FromRow)]
pub struct DepotTotalRow {
    pub product_id: Uuid,
    pub depot_id: Uuid,
    pub depot_code: String,
    pub depot_name: String,
    pub quantity_base: i64,
    pub stock_value: Decimal,
}

/// Totaux par produit (page), sur les dépôts visibles : actifs, et pour les non-Admin ceux de
/// `user_depots`.
pub async fn product_totals(
    db: &PgPool,
    user_id: Uuid,
    all_depots: bool,
    like: Option<&str>,
    limit: i64,
    offset: i64,
) -> Result<Vec<ProductTotalRow>, sqlx::Error> {
    sqlx::query_as::<_, ProductTotalRow>(
        "WITH visible AS (SELECT d.id FROM depots d WHERE d.is_active \
             AND ($1 OR d.id IN (SELECT depot_id FROM user_depots WHERE user_id = $2))) \
         SELECT p.id AS product_id, p.sku, p.name, \
                SUM(si.quantity_base)::BIGINT AS quantity_base, \
                SUM(si.stock_value) AS stock_value \
         FROM stock_items si \
         JOIN visible v ON v.id = si.depot_id \
         JOIN products p ON p.id = si.product_id \
         WHERE ($3::text IS NULL OR p.name ILIKE $3 ESCAPE '\\' OR p.sku ILIKE $3 ESCAPE '\\') \
         GROUP BY p.id, p.sku, p.name \
         ORDER BY p.name, p.id \
         LIMIT $4 OFFSET $5",
    )
    .bind(all_depots)
    .bind(user_id)
    .bind(like)
    .bind(limit)
    .bind(offset)
    .fetch_all(db)
    .await
}

/// Détail par dépôt visible des produits donnés (mêmes règles de visibilité).
pub async fn depot_totals(
    db: &PgPool,
    user_id: Uuid,
    all_depots: bool,
    product_ids: &[Uuid],
) -> Result<Vec<DepotTotalRow>, sqlx::Error> {
    sqlx::query_as::<_, DepotTotalRow>(
        "WITH visible AS (SELECT d.id FROM depots d WHERE d.is_active \
             AND ($1 OR d.id IN (SELECT depot_id FROM user_depots WHERE user_id = $2))) \
         SELECT si.product_id, d.id AS depot_id, d.code AS depot_code, d.name AS depot_name, \
                si.quantity_base, si.stock_value \
         FROM stock_items si \
         JOIN visible v ON v.id = si.depot_id \
         JOIN depots d ON d.id = si.depot_id \
         WHERE si.product_id = ANY($3) \
         ORDER BY d.code",
    )
    .bind(all_depots)
    .bind(user_id)
    .bind(product_ids)
    .fetch_all(db)
    .await
}
