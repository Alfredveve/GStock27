use rust_decimal::Decimal;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::models::container::{
    CompositionItem, Container, ContainerBalance, ContainerMovement, ContainerMovementView,
};

// ------------------------------------ Catalogue ------------------------------------

pub async fn list(db: &PgPool, include_inactive: bool) -> Result<Vec<Container>, sqlx::Error> {
    sqlx::query_as::<_, Container>(
        "SELECT id, code, name, deposit_price, is_active, created_at, updated_at \
         FROM containers WHERE ($1 OR is_active) ORDER BY lower(code)",
    )
    .bind(include_inactive)
    .fetch_all(db)
    .await
}

pub async fn find_many(
    conn: &mut PgConnection,
    ids: &[Uuid],
) -> Result<Vec<Container>, sqlx::Error> {
    sqlx::query_as::<_, Container>(
        "SELECT id, code, name, deposit_price, is_active, created_at, updated_at \
         FROM containers WHERE id = ANY($1)",
    )
    .bind(ids)
    .fetch_all(conn)
    .await
}

pub async fn lock(conn: &mut PgConnection, id: Uuid) -> Result<Option<Container>, sqlx::Error> {
    sqlx::query_as::<_, Container>(
        "SELECT id, code, name, deposit_price, is_active, created_at, updated_at \
         FROM containers WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

pub async fn insert(
    conn: &mut PgConnection,
    code: &str,
    name: &str,
    deposit_price: Decimal,
) -> Result<Container, sqlx::Error> {
    sqlx::query_as::<_, Container>(
        "INSERT INTO containers (code, name, deposit_price) VALUES ($1, $2, $3) \
         RETURNING id, code, name, deposit_price, is_active, created_at, updated_at",
    )
    .bind(code)
    .bind(name)
    .bind(deposit_price)
    .fetch_one(conn)
    .await
}

pub async fn update(conn: &mut PgConnection, c: &Container) -> Result<Container, sqlx::Error> {
    sqlx::query_as::<_, Container>(
        "UPDATE containers SET code = $2, name = $3, deposit_price = $4, is_active = $5 \
         WHERE id = $1 \
         RETURNING id, code, name, deposit_price, is_active, created_at, updated_at",
    )
    .bind(c.id)
    .bind(&c.code)
    .bind(&c.name)
    .bind(c.deposit_price)
    .bind(c.is_active)
    .fetch_one(conn)
    .await
}

// ----------------------------------- Composition -----------------------------------

pub async fn composition_for(
    conn: &mut PgConnection,
    packaging_ids: &[Uuid],
) -> Result<Vec<CompositionItem>, sqlx::Error> {
    sqlx::query_as::<_, CompositionItem>(
        "SELECT pc.packaging_id, pc.container_id, c.code, c.name, pc.quantity \
         FROM packaging_containers pc JOIN containers c ON c.id = pc.container_id \
         WHERE pc.packaging_id = ANY($1) ORDER BY pc.packaging_id, lower(c.code)",
    )
    .bind(packaging_ids)
    .fetch_all(conn)
    .await
}

/// Vide la composition d'un conditionnement. Datée dans la même transaction : la composition
/// n'a pas d'horodatage propre, c'est l'emballage parent que le pull `sync/pull` renvoie.
pub async fn clear_composition(
    conn: &mut PgConnection,
    packaging_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE product_packagings SET updated_at = now() WHERE id = $1")
        .bind(packaging_id)
        .execute(&mut *conn)
        .await?;
    sqlx::query("DELETE FROM packaging_containers WHERE packaging_id = $1")
        .bind(packaging_id)
        .execute(conn)
        .await
        .map(|_| ())
}

pub async fn add_composition(
    conn: &mut PgConnection,
    packaging_id: Uuid,
    container_id: Uuid,
    quantity: i32,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO packaging_containers (packaging_id, container_id, quantity) VALUES ($1, $2, $3)",
    )
    .bind(packaging_id)
    .bind(container_id)
    .bind(quantity)
    .execute(conn)
    .await
    .map(|_| ())
}

// ------------------------------------- Soldes -------------------------------------

/// Vides du dépôt, ligne créée au besoin puis verrouillée.
pub async fn lock_empty(
    conn: &mut PgConnection,
    depot_id: Uuid,
    container_id: Uuid,
) -> Result<i64, sqlx::Error> {
    sqlx::query(
        "INSERT INTO container_stock (depot_id, container_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
    )
    .bind(depot_id)
    .bind(container_id)
    .execute(&mut *conn)
    .await?;
    sqlx::query_scalar(
        "SELECT quantity FROM container_stock WHERE depot_id = $1 AND container_id = $2 FOR UPDATE",
    )
    .bind(depot_id)
    .bind(container_id)
    .fetch_one(conn)
    .await
}

pub async fn add_empty(
    conn: &mut PgConnection,
    depot_id: Uuid,
    container_id: Uuid,
    delta: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE container_stock SET quantity = quantity + $3 WHERE depot_id = $1 AND container_id = $2",
    )
    .bind(depot_id)
    .bind(container_id)
    .bind(delta)
    .execute(conn)
    .await
    .map(|_| ())
}

pub async fn lock_customer(
    conn: &mut PgConnection,
    customer_id: Uuid,
    container_id: Uuid,
) -> Result<i64, sqlx::Error> {
    sqlx::query(
        "INSERT INTO customer_containers (customer_id, container_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
    )
    .bind(customer_id)
    .bind(container_id)
    .execute(&mut *conn)
    .await?;
    sqlx::query_scalar(
        "SELECT quantity FROM customer_containers WHERE customer_id = $1 AND container_id = $2 FOR UPDATE",
    )
    .bind(customer_id)
    .bind(container_id)
    .fetch_one(conn)
    .await
}

pub async fn add_customer(
    conn: &mut PgConnection,
    customer_id: Uuid,
    container_id: Uuid,
    delta: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE customer_containers SET quantity = quantity + $3 WHERE customer_id = $1 AND container_id = $2",
    )
    .bind(customer_id)
    .bind(container_id)
    .bind(delta)
    .execute(conn)
    .await
    .map(|_| ())
}

pub async fn lock_supplier(
    conn: &mut PgConnection,
    supplier_id: Uuid,
    container_id: Uuid,
) -> Result<i64, sqlx::Error> {
    sqlx::query(
        "INSERT INTO supplier_containers (supplier_id, container_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
    )
    .bind(supplier_id)
    .bind(container_id)
    .execute(&mut *conn)
    .await?;
    sqlx::query_scalar(
        "SELECT quantity FROM supplier_containers WHERE supplier_id = $1 AND container_id = $2 FOR UPDATE",
    )
    .bind(supplier_id)
    .bind(container_id)
    .fetch_one(conn)
    .await
}

pub async fn add_supplier(
    conn: &mut PgConnection,
    supplier_id: Uuid,
    container_id: Uuid,
    delta: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE supplier_containers SET quantity = quantity + $3 WHERE supplier_id = $1 AND container_id = $2",
    )
    .bind(supplier_id)
    .bind(container_id)
    .bind(delta)
    .execute(conn)
    .await
    .map(|_| ())
}

pub async fn depot_balances(
    db: &PgPool,
    depot_id: Uuid,
) -> Result<Vec<ContainerBalance>, sqlx::Error> {
    sqlx::query_as::<_, ContainerBalance>(
        "SELECT c.id AS container_id, c.code, c.name, s.quantity, c.deposit_price, \
                s.quantity * c.deposit_price AS deposit_value \
         FROM container_stock s JOIN containers c ON c.id = s.container_id \
         WHERE s.depot_id = $1 AND s.quantity <> 0 ORDER BY lower(c.code)",
    )
    .bind(depot_id)
    .fetch_all(db)
    .await
}

pub async fn customer_balances(
    db: &PgPool,
    customer_id: Uuid,
) -> Result<Vec<ContainerBalance>, sqlx::Error> {
    sqlx::query_as::<_, ContainerBalance>(
        "SELECT c.id AS container_id, c.code, c.name, b.quantity, c.deposit_price, \
                b.quantity * c.deposit_price AS deposit_value \
         FROM customer_containers b JOIN containers c ON c.id = b.container_id \
         WHERE b.customer_id = $1 AND b.quantity <> 0 ORDER BY lower(c.code)",
    )
    .bind(customer_id)
    .fetch_all(db)
    .await
}

pub async fn supplier_balances(
    db: &PgPool,
    supplier_id: Uuid,
) -> Result<Vec<ContainerBalance>, sqlx::Error> {
    sqlx::query_as::<_, ContainerBalance>(
        "SELECT c.id AS container_id, c.code, c.name, b.quantity, c.deposit_price, \
                b.quantity * c.deposit_price AS deposit_value \
         FROM supplier_containers b JOIN containers c ON c.id = b.container_id \
         WHERE b.supplier_id = $1 AND b.quantity <> 0 ORDER BY lower(c.code)",
    )
    .bind(supplier_id)
    .fetch_all(db)
    .await
}

// ------------------------------------- Journal -------------------------------------

pub struct NewMovement<'a> {
    pub operation_id: Uuid,
    pub depot_id: Uuid,
    pub container_id: Uuid,
    pub movement_type: &'a str,
    pub empty_delta: i64,
    pub party_delta: i64,
    pub customer_id: Option<Uuid>,
    pub supplier_id: Option<Uuid>,
    pub reference_type: Option<&'a str>,
    pub reference_id: Option<&'a str>,
    pub user_id: Uuid,
    pub reason: Option<&'a str>,
}

pub async fn insert_movement(
    conn: &mut PgConnection,
    m: NewMovement<'_>,
) -> Result<ContainerMovement, sqlx::Error> {
    sqlx::query_as::<_, ContainerMovement>(
        "INSERT INTO container_movements (operation_id, depot_id, container_id, movement_type, \
                empty_delta, party_delta, customer_id, supplier_id, reference_type, reference_id, \
                user_id, reason) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12) \
         RETURNING id, operation_id, depot_id, container_id, movement_type, empty_delta, \
                   party_delta, customer_id, supplier_id, reference_type, reference_id, user_id, \
                   reason, created_at",
    )
    .bind(m.operation_id)
    .bind(m.depot_id)
    .bind(m.container_id)
    .bind(m.movement_type)
    .bind(m.empty_delta)
    .bind(m.party_delta)
    .bind(m.customer_id)
    .bind(m.supplier_id)
    .bind(m.reference_type)
    .bind(m.reference_id)
    .bind(m.user_id)
    .bind(m.reason)
    .fetch_one(conn)
    .await
}

pub async fn movements_for(
    conn: &mut PgConnection,
    reference_type: &str,
    reference_id: &str,
) -> Result<Vec<ContainerMovement>, sqlx::Error> {
    sqlx::query_as::<_, ContainerMovement>(
        "SELECT id, operation_id, depot_id, container_id, movement_type, empty_delta, party_delta, \
                customer_id, supplier_id, reference_type, reference_id, user_id, reason, created_at \
         FROM container_movements WHERE reference_type = $1 AND reference_id = $2 ORDER BY id",
    )
    .bind(reference_type)
    .bind(reference_id)
    .fetch_all(conn)
    .await
}

pub async fn list_movements(
    db: &PgPool,
    depot_id: Uuid,
    container_id: Option<Uuid>,
    limit: i64,
    offset: i64,
) -> Result<Vec<ContainerMovementView>, sqlx::Error> {
    sqlx::query_as::<_, ContainerMovementView>(
        "SELECT m.id, m.operation_id, m.depot_id, m.container_id, m.movement_type, m.empty_delta, \
                m.party_delta, m.customer_id, m.supplier_id, m.reference_type, m.reference_id, \
                m.user_id, m.reason, m.created_at, c.name AS container_name, \
                cu.name AS customer_name, su.name AS supplier_name, u.full_name AS user_name, \
                COALESCE(sa.number, pu.number) AS document_number \
         FROM container_movements m \
         JOIN containers c ON c.id = m.container_id \
         JOIN users u ON u.id = m.user_id \
         LEFT JOIN customers cu ON cu.id = m.customer_id \
         LEFT JOIN suppliers su ON su.id = m.supplier_id \
         LEFT JOIN sales sa ON m.reference_type = 'sale' AND sa.id::text = m.reference_id \
         LEFT JOIN purchases pu ON m.reference_type = 'purchase' AND pu.id::text = m.reference_id \
         WHERE m.depot_id = $1 AND ($2::uuid IS NULL OR m.container_id = $2) \
         ORDER BY m.id DESC LIMIT $3 OFFSET $4",
    )
    .bind(depot_id)
    .bind(container_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(db)
    .await
}
