//! Schéma du mode hors ligne : historique des prix, stock négatif stockable.
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R};
use gstock27_backend::models::user::Role;
use rust_decimal::Decimal;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

async fn product(c: &Ctx, admin: &str) -> R<(Uuid, Uuid)> {
    let (st, p) = c
        .call(
            Method::POST,
            "/products",
            admin,
            Some(json!({
                "sku": "BRA", "name": "Bière",
                "base_unit": {"name": "bouteille", "price_retail": "650"}
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{p}");
    let pid: Uuid = p["id"].as_str().ok_or("id")?.parse()?;
    let pk: Uuid = p["packagings"][0]["id"].as_str().ok_or("pk")?.parse()?;
    Ok((pid, pk))
}

#[sqlx::test]
async fn price_change_writes_history(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (pid, pk) = product(&c, &admin).await?;
    let (st, v) = c
        .call(
            Method::PATCH,
            &format!("/products/{pid}/packagings/{pk}"),
            &admin,
            Some(json!({"price_retail": "700"})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    let rows: Vec<(Decimal, bool)> = sqlx::query_as(
        "SELECT price, valid_to IS NULL FROM packaging_price_history \
         WHERE packaging_id = $1 AND price_type = 'retail' ORDER BY valid_from, valid_to NULLS LAST",
    )
    .bind(pk)
    .fetch_all(&c.db)
    .await?;
    assert_eq!(
        rows,
        vec![(Decimal::from(650), false), (Decimal::from(700), true)]
    );
    Ok(())
}

#[sqlx::test]
async fn negative_stock_is_storable(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, d) = c
        .call(
            Method::POST,
            "/depots",
            &admin,
            Some(json!({"code": "D1", "name": "Central"})),
        )
        .await?;
    let depot: Uuid = d["id"].as_str().ok_or("id")?.parse()?;
    let (pid, _) = product(&c, &admin).await?;
    sqlx::query("INSERT INTO stock_items (depot_id, product_id) VALUES ($1, $2)")
        .bind(depot)
        .bind(pid)
        .execute(&c.db)
        .await?;
    sqlx::query(
        "UPDATE stock_items SET quantity_base = -3, stock_value = -1500 WHERE product_id = $1",
    )
    .bind(pid)
    .execute(&c.db)
    .await?;
    let bad = sqlx::query(
        "UPDATE stock_items SET quantity_base = -3, stock_value = 10 WHERE product_id = $1",
    )
    .bind(pid)
    .execute(&c.db)
    .await;
    assert!(bad.is_err(), "valeur positive sur stock négatif refusée");
    Ok(())
}
