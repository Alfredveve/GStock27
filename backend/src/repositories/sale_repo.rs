use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::models::sale::{Sale, SaleContainer, SaleLine, SaleNames, SalePayment, SaleSummary};

/// Prochain numéro (verrouille la ligne compteur jusqu'à la fin de la transaction).
pub async fn next_number(
    conn: &mut PgConnection,
    depot_id: Uuid,
    doc_type: &str,
    period: i32,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO document_counters (depot_id, doc_type, period, last_value) VALUES ($1, $2, $3, 1) \
         ON CONFLICT (depot_id, doc_type, period) \
         DO UPDATE SET last_value = document_counters.last_value + 1 \
         RETURNING last_value",
    )
    .bind(depot_id)
    .bind(doc_type)
    .bind(period)
    .fetch_one(conn)
    .await
}

pub async fn depot_code(conn: &mut PgConnection, depot_id: Uuid) -> Result<String, sqlx::Error> {
    sqlx::query_scalar("SELECT code FROM depots WHERE id = $1")
        .bind(depot_id)
        .fetch_one(conn)
        .await
}

/// Conditionnement vendable : prix + statut produit.
#[derive(Debug, sqlx::FromRow)]
pub struct SellablePackaging {
    pub packaging_id: Uuid,
    pub product_id: Uuid,
    /// Nom du produit (pour les messages d'erreur : « BOUTEILLE » seul ne dit pas de quel produit).
    pub product_name: String,
    pub name: String,
    pub units_per_package: i32,
    pub is_base: bool,
    pub price_retail: Option<Decimal>,
    pub price_wholesale: Option<Decimal>,
    pub is_sellable: bool,
    pub packaging_active: bool,
    pub product_active: bool,
    pub track_stock: bool,
    /// Seuil de marge propre au produit (%) ; `None` = seuil global.
    pub margin_threshold: Option<Decimal>,
}

pub async fn sellable_packagings(
    conn: &mut PgConnection,
    ids: &[Uuid],
) -> Result<Vec<SellablePackaging>, sqlx::Error> {
    sqlx::query_as::<_, SellablePackaging>(
        "SELECT pk.id AS packaging_id, pk.product_id, p.name AS product_name, pk.name, pk.units_per_package, pk.is_base, \
                pk.price_retail, pk.price_wholesale, pk.is_sellable, \
                pk.is_active AS packaging_active, p.is_active AS product_active, p.track_stock, \
                p.margin_threshold \
         FROM product_packagings pk JOIN products p ON p.id = pk.product_id \
         WHERE pk.id = ANY($1)",
    )
    .bind(ids)
    .fetch_all(conn)
    .await
}

pub struct NewSale<'a> {
    pub depot_id: Uuid,
    pub number: &'a str,
    pub seller_id: Uuid,
    pub price_type: &'a str,
    pub subtotal: Decimal,
    pub discount_total: Decimal,
    pub total: Decimal,
    pub paid_total: Decimal,
    pub change_due: Decimal,
    pub stock_operation_id: Uuid,
    pub notes: Option<&'a str>,
    pub customer_id: Option<Uuid>,
    /// Consigne facturée (hors total) : paid_total = total + deposit_total + change_due.
    pub deposit_total: Decimal,
    /// Client de passage (fiche par téléphone).
    pub walk_in: bool,
}

pub async fn insert_sale(conn: &mut PgConnection, s: NewSale<'_>) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO sales (depot_id, number, seller_id, price_type, subtotal, discount_total, \
                total, paid_total, change_due, stock_operation_id, notes, customer_id, deposit_total, walk_in) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14) RETURNING id",
    )
    .bind(s.depot_id)
    .bind(s.number)
    .bind(s.seller_id)
    .bind(s.price_type)
    .bind(s.subtotal)
    .bind(s.discount_total)
    .bind(s.total)
    .bind(s.paid_total)
    .bind(s.change_due)
    .bind(s.stock_operation_id)
    .bind(s.notes)
    .bind(s.customer_id)
    .bind(s.deposit_total)
    .bind(s.walk_in)
    .fetch_one(conn)
    .await
}

pub async fn insert_container(
    conn: &mut PgConnection,
    c: &SaleContainer,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO sale_containers (sale_id, container_id, quantity_out, quantity_returned, \
                deposit_quantity, deposit_price, deposit_amount) \
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(c.sale_id)
    .bind(c.container_id)
    .bind(c.quantity_out)
    .bind(c.quantity_returned)
    .bind(c.deposit_quantity)
    .bind(c.deposit_price)
    .bind(c.deposit_amount)
    .execute(conn)
    .await
    .map(|_| ())
}

pub async fn containers(
    conn: &mut PgConnection,
    sale_id: Uuid,
) -> Result<Vec<SaleContainer>, sqlx::Error> {
    sqlx::query_as::<_, SaleContainer>(
        "SELECT sale_id, container_id, quantity_out, quantity_returned, deposit_quantity, \
                deposit_price, deposit_amount \
         FROM sale_containers WHERE sale_id = $1 ORDER BY container_id",
    )
    .bind(sale_id)
    .fetch_all(conn)
    .await
}

pub async fn set_cost_total(
    conn: &mut PgConnection,
    id: Uuid,
    cost: Decimal,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE sales SET cost_total = $2 WHERE id = $1")
        .bind(id)
        .bind(cost)
        .execute(conn)
        .await
        .map(|_| ())
}

pub async fn set_cash_session(
    conn: &mut PgConnection,
    id: Uuid,
    session_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE sales SET cash_session_id = $2 WHERE id = $1")
        .bind(id)
        .bind(session_id)
        .execute(conn)
        .await
        .map(|_| ())
}

pub struct NewLine {
    pub sale_id: Uuid,
    pub line_no: i32,
    pub product_id: Uuid,
    pub packaging_id: Uuid,
    pub quantity: i64,
    pub quantity_base: i64,
    pub unit_price: Decimal,
    pub discount: Decimal,
    pub line_total: Decimal,
    pub cost_amount: Decimal,
    pub shortage_base: i64,
    pub price_mismatch: bool,
}

pub async fn insert_line(conn: &mut PgConnection, l: NewLine) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO sale_lines (sale_id, line_no, product_id, packaging_id, quantity, quantity_base, \
                unit_price, discount, line_total, cost_amount, shortage_base, price_mismatch) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
    )
    .bind(l.sale_id)
    .bind(l.line_no)
    .bind(l.product_id)
    .bind(l.packaging_id)
    .bind(l.quantity)
    .bind(l.quantity_base)
    .bind(l.unit_price)
    .bind(l.discount)
    .bind(l.line_total)
    .bind(l.cost_amount)
    .bind(l.shortage_base)
    .bind(l.price_mismatch)
    .execute(conn)
    .await
    .map(|_| ())
}

/// Marque une vente comme encaissée hors ligne (référence du ticket provisoire, heure appareil).
pub async fn set_offline(
    conn: &mut PgConnection,
    sale_id: Uuid,
    offline_ref: &str,
    client_created_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE sales SET is_offline = true, offline_ref = $2, client_created_at = $3 WHERE id = $1",
    )
    .bind(sale_id)
    .bind(offline_ref)
    .bind(client_created_at)
    .execute(conn)
    .await
    .map(|_| ())
}

/// Référence hors ligne déjà utilisée dans ce dépôt ?
pub async fn offline_ref_taken(
    conn: &mut PgConnection,
    depot_id: Uuid,
    offline_ref: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM sales WHERE depot_id = $1 AND offline_ref = $2)",
    )
    .bind(depot_id)
    .bind(offline_ref)
    .fetch_one(conn)
    .await
}

pub async fn insert_payment(
    conn: &mut PgConnection,
    sale_id: Uuid,
    method: &str,
    amount: Decimal,
    reference: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO sale_payments (sale_id, method, amount, reference) VALUES ($1, $2, $3, $4)",
    )
    .bind(sale_id)
    .bind(method)
    .bind(amount)
    .bind(reference)
    .execute(conn)
    .await
    .map(|_| ())
}

pub async fn find(conn: &mut PgConnection, id: Uuid) -> Result<Option<Sale>, sqlx::Error> {
    sqlx::query_as::<_, Sale>(
        "SELECT id, depot_id, number, seller_id, price_type, status, subtotal, discount_total, total, \
                paid_total, change_due, cost_total, stock_operation_id, notes, created_at, updated_at, \
                cancelled_at, cancelled_by, cancel_reason, cash_session_id, customer_id, walk_in, deposit_total, \
                is_offline, offline_ref, client_created_at \
         FROM sales WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

/// Verrouille la vente (`FOR UPDATE`) : sérialise les annulations concurrentes.
/// Renvoie (depot_id, status).
pub async fn lock(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<(Uuid, String)>, sqlx::Error> {
    sqlx::query_as("SELECT depot_id, status FROM sales WHERE id = $1 FOR UPDATE")
        .bind(id)
        .fetch_optional(conn)
        .await
}

pub async fn mark_cancelled(
    conn: &mut PgConnection,
    id: Uuid,
    by: Uuid,
    reason: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE sales SET status = 'cancelled', cancelled_at = now(), cancelled_by = $2, \
                cancel_reason = $3 WHERE id = $1",
    )
    .bind(id)
    .bind(by)
    .bind(reason)
    .execute(conn)
    .await
    .map(|_| ())
}

pub async fn lines(conn: &mut PgConnection, sale_id: Uuid) -> Result<Vec<SaleLine>, sqlx::Error> {
    sqlx::query_as::<_, SaleLine>(
        "SELECT l.id, l.sale_id, l.line_no, l.product_id, l.packaging_id, l.quantity, \
                l.quantity_base, l.unit_price, l.discount, l.line_total, l.cost_amount, \
                l.returned_quantity, l.shortage_base, l.price_mismatch, \
                p.name AS product_name, k.name AS packaging_name \
         FROM sale_lines l \
         JOIN products p ON p.id = l.product_id \
         JOIN product_packagings k ON k.id = l.packaging_id \
         WHERE l.sale_id = $1 ORDER BY l.line_no",
    )
    .bind(sale_id)
    .fetch_all(conn)
    .await
}

pub async fn payments(
    conn: &mut PgConnection,
    sale_id: Uuid,
) -> Result<Vec<SalePayment>, sqlx::Error> {
    sqlx::query_as::<_, SalePayment>(
        "SELECT id, sale_id, method, amount, reference, created_at \
         FROM sale_payments WHERE sale_id = $1 ORDER BY created_at, id",
    )
    .bind(sale_id)
    .fetch_all(conn)
    .await
}

pub struct SaleFilter {
    pub depot_id: Uuid,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    pub seller_id: Option<Uuid>,
    pub status: Option<&'static str>,
    pub q: Option<String>,
    pub limit: i64,
    pub offset: i64,
}

/// Historique : noms du vendeur et du client, sans coût ni marge.
pub async fn list(db: &PgPool, f: SaleFilter) -> Result<Vec<SaleSummary>, sqlx::Error> {
    sqlx::query_as::<_, SaleSummary>(
        "SELECT s.id, s.number, s.status, s.created_at, s.seller_id, u.full_name AS seller_name, \
                s.customer_id, c.name AS customer_name, s.subtotal, s.discount_total, s.total, \
                s.deposit_total, s.paid_total, s.change_due, s.cancelled_at, s.offline_ref, s.walk_in \
         FROM sales s \
         JOIN users u ON u.id = s.seller_id \
         LEFT JOIN customers c ON c.id = s.customer_id \
         WHERE s.depot_id = $1 \
           AND ($2::timestamptz IS NULL OR s.created_at >= $2) \
           AND ($3::timestamptz IS NULL OR s.created_at < $3) \
           AND ($4::uuid IS NULL OR s.seller_id = $4) \
           AND ($5::text IS NULL OR s.status = $5) \
           AND ($6::text IS NULL OR strpos(lower(s.number), lower($6)) > 0 \
                OR strpos(lower(COALESCE(s.offline_ref, '')), lower($6)) > 0) \
         ORDER BY s.created_at DESC, s.id DESC LIMIT $7 OFFSET $8",
    )
    .bind(f.depot_id)
    .bind(f.from)
    .bind(f.to)
    .bind(f.seller_id)
    .bind(f.status)
    .bind(f.q)
    .bind(f.limit)
    .bind(f.offset)
    .fetch_all(db)
    .await
}

/// Noms affichés dans le détail d'une vente.
pub async fn names(conn: &mut PgConnection, sale_id: Uuid) -> Result<SaleNames, sqlx::Error> {
    sqlx::query_as::<_, SaleNames>(
        "SELECT u.full_name AS seller_name, c.name AS customer_name, \
                x.full_name AS cancelled_by_name, i.id AS invoice_id, i.number AS invoice_number \
         FROM sales s \
         JOIN users u ON u.id = s.seller_id \
         LEFT JOIN customers c ON c.id = s.customer_id \
         LEFT JOIN users x ON x.id = s.cancelled_by \
         LEFT JOIN invoices i ON i.sale_id = s.id \
         WHERE s.id = $1",
    )
    .bind(sale_id)
    .fetch_one(conn)
    .await
}
