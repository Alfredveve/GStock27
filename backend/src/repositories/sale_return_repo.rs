use rust_decimal::Decimal;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::models::sale_return::{SaleReturn, SaleReturnLine};

/// Ligne de vente sous verrou (la vente est déjà verrouillée) + cumuls déjà retournés.
#[derive(Debug, sqlx::FromRow)]
pub struct ReturnableLine {
    pub id: Uuid,
    pub line_no: i32,
    pub product_id: Uuid,
    pub packaging_id: Uuid,
    pub quantity: i64,
    pub quantity_base: i64,
    pub line_total: Decimal,
    pub cost_amount: Decimal,
    pub returned_quantity: i64,
    pub refunded: Decimal,
    pub cost_returned: Decimal,
}

pub async fn returnable_lines(
    conn: &mut PgConnection,
    sale_id: Uuid,
) -> Result<Vec<ReturnableLine>, sqlx::Error> {
    sqlx::query_as::<_, ReturnableLine>(
        "SELECT l.id, l.line_no, l.product_id, l.packaging_id, l.quantity, l.quantity_base, \
                l.line_total, l.cost_amount, l.returned_quantity, \
                COALESCE((SELECT sum(r.refund_amount) FROM sale_return_lines r \
                          WHERE r.sale_line_id = l.id), 0) AS refunded, \
                COALESCE((SELECT sum(r.cost_amount) FROM sale_return_lines r \
                          WHERE r.sale_line_id = l.id), 0) AS cost_returned \
         FROM sale_lines l WHERE l.sale_id = $1 ORDER BY l.line_no FOR UPDATE OF l",
    )
    .bind(sale_id)
    .fetch_all(conn)
    .await
}

/// Lignes de vente qui ont fait l'objet d'une sortie de stock (produits stockés).
pub async fn stocked_products(
    conn: &mut PgConnection,
    sale_id: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT DISTINCT product_id FROM stock_movements \
         WHERE reference_type = 'sale' AND reference_id = $1::text AND movement_type = 'sale'",
    )
    .bind(sale_id)
    .fetch_all(conn)
    .await
}

pub async fn has_returns(conn: &mut PgConnection, sale_id: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM sale_returns WHERE sale_id = $1)")
        .bind(sale_id)
        .fetch_one(conn)
        .await
}

pub struct NewReturn<'a> {
    pub sale_id: Uuid,
    pub depot_id: Uuid,
    pub number: &'a str,
    pub user_id: Uuid,
    pub reason: &'a str,
    pub refund_method: &'a str,
    pub refund_total: Decimal,
    pub cost_total: Decimal,
    pub stock_operation_id: Uuid,
}

pub async fn insert(conn: &mut PgConnection, r: NewReturn<'_>) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO sale_returns (sale_id, depot_id, number, user_id, reason, refund_method, \
                refund_total, cost_total, stock_operation_id) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) RETURNING id",
    )
    .bind(r.sale_id)
    .bind(r.depot_id)
    .bind(r.number)
    .bind(r.user_id)
    .bind(r.reason)
    .bind(r.refund_method)
    .bind(r.refund_total)
    .bind(r.cost_total)
    .bind(r.stock_operation_id)
    .fetch_one(conn)
    .await
}

pub struct NewReturnLine {
    pub return_id: Uuid,
    pub sale_line_id: Uuid,
    pub line_no: i32,
    pub product_id: Uuid,
    pub packaging_id: Uuid,
    pub quantity: i64,
    pub quantity_base: i64,
    pub restocked: bool,
    pub refund_amount: Decimal,
    pub cost_amount: Decimal,
}

/// Insère la ligne de retour et cumule la quantité retournée sur la ligne de vente.
pub async fn insert_line(conn: &mut PgConnection, l: NewReturnLine) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO sale_return_lines (return_id, sale_line_id, line_no, product_id, packaging_id, \
                quantity, quantity_base, restocked, refund_amount, cost_amount) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
    )
    .bind(l.return_id)
    .bind(l.sale_line_id)
    .bind(l.line_no)
    .bind(l.product_id)
    .bind(l.packaging_id)
    .bind(l.quantity)
    .bind(l.quantity_base)
    .bind(l.restocked)
    .bind(l.refund_amount)
    .bind(l.cost_amount)
    .execute(&mut *conn)
    .await?;
    sqlx::query("UPDATE sale_lines SET returned_quantity = returned_quantity + $2 WHERE id = $1")
        .bind(l.sale_line_id)
        .bind(l.quantity)
        .execute(conn)
        .await
        .map(|_| ())
}

pub async fn find(conn: &mut PgConnection, id: Uuid) -> Result<Option<SaleReturn>, sqlx::Error> {
    sqlx::query_as::<_, SaleReturn>(
        "SELECT r.id, r.sale_id, r.depot_id, r.number, r.user_id, r.reason, r.refund_method, \
                r.refund_total, r.cost_total, r.stock_operation_id, r.created_at, r.updated_at, \
                u.full_name AS user_name, s.number AS sale_number, \
                c.id AS credit_note_id, c.number AS credit_note_number \
         FROM sale_returns r JOIN users u ON u.id = r.user_id JOIN sales s ON s.id = r.sale_id \
         LEFT JOIN credit_notes c ON c.sale_return_id = r.id \
         WHERE r.id = $1",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

pub async fn list_for_sale(
    conn: &mut PgConnection,
    sale_id: Uuid,
) -> Result<Vec<SaleReturn>, sqlx::Error> {
    sqlx::query_as::<_, SaleReturn>(
        "SELECT r.id, r.sale_id, r.depot_id, r.number, r.user_id, r.reason, r.refund_method, \
                r.refund_total, r.cost_total, r.stock_operation_id, r.created_at, r.updated_at, \
                u.full_name AS user_name, s.number AS sale_number, \
                c.id AS credit_note_id, c.number AS credit_note_number \
         FROM sale_returns r JOIN users u ON u.id = r.user_id JOIN sales s ON s.id = r.sale_id \
         LEFT JOIN credit_notes c ON c.sale_return_id = r.id \
         WHERE r.sale_id = $1 ORDER BY r.created_at, r.id",
    )
    .bind(sale_id)
    .fetch_all(conn)
    .await
}

pub async fn lines(
    conn: &mut PgConnection,
    return_id: Uuid,
) -> Result<Vec<SaleReturnLine>, sqlx::Error> {
    sqlx::query_as::<_, SaleReturnLine>(
        "SELECT l.id, l.return_id, l.sale_line_id, l.line_no, l.product_id, l.packaging_id, \
                l.quantity, l.quantity_base, l.restocked, l.refund_amount, l.cost_amount, \
                p.name AS product_name, k.name AS packaging_name \
         FROM sale_return_lines l \
         JOIN products p ON p.id = l.product_id \
         JOIN product_packagings k ON k.id = l.packaging_id \
         WHERE l.return_id = $1 ORDER BY l.line_no",
    )
    .bind(return_id)
    .fetch_all(conn)
    .await
}
