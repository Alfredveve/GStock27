//! Stock négatif (ventes hors ligne) : manque valorisé au dernier CUMP, recouvrement des
//! soldes négatifs par déconditionnement à l'entrée, refus du manque hors mode hors ligne.
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::{
    errors::AppError,
    models::{stock::MovementType, user::Role},
    repositories::stock_repo::{self, PackagingInfo},
    services::stock_service::{self, MoveCtx, Valuation},
};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

struct Shop {
    depot: Uuid,
    product: Uuid,
    bouteille: Uuid,
    casier: Uuid,
}

/// Bière bouteille / casier 24, stock initial : 1 casier à 12 000 (CUMP 500).
async fn shop(c: &Ctx, admin: &str) -> R<Shop> {
    let (_, d) = c
        .call(
            Method::POST,
            "/depots",
            admin,
            Some(json!({"code": "D1", "name": "Central"})),
        )
        .await?;
    let (st, p) = c
        .call(
            Method::POST,
            "/products",
            admin,
            Some(json!({
                "sku": "BRA", "name": "Bière",
                "base_unit": {"name": "bouteille", "price_retail": "650"},
                "packagings": [{"name": "casier", "units_per_package": 24}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{p}");
    let pk = |i: usize| -> R<Uuid> {
        Ok(p["packagings"][i]["id"]
            .as_str()
            .ok_or("packaging")?
            .parse()?)
    };
    let s = Shop {
        depot: id_of(&d)?,
        product: id_of(&p)?,
        bouteille: pk(0)?,
        casier: pk(1)?,
    };
    let (st, r) = c
        .call(
            Method::POST,
            &format!("/depots/{}/stock/adjustments", s.depot),
            admin,
            Some(json!({
                "idempotency_key": "stock-init-01", "reason": "stock initial",
                "lines": [{"packaging_id": s.casier, "quantity": 1, "unit_cost": "12000"}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{r}");
    Ok(s)
}

fn ctx(depot: Uuid, t: MovementType) -> MoveCtx<'static> {
    MoveCtx {
        operation_id: Uuid::new_v4(),
        depot_id: depot,
        user_id: None,
        movement_type: t,
        reference_type: None,
        reference_id: None,
        reason: None,
    }
}

async fn info(c: &Ctx, pk: Uuid) -> R<PackagingInfo> {
    let mut conn = c.db.acquire().await?;
    Ok(stock_repo::packaging_infos(&mut conn, &[pk])
        .await?
        .pop()
        .ok_or("conditionnement")?)
}

async fn totals(c: &Ctx, s: &Shop) -> R<(i64, Decimal)> {
    Ok(sqlx::query_as(
        "SELECT quantity_base, stock_value FROM stock_items WHERE depot_id = $1 AND product_id = $2",
    )
    .bind(s.depot)
    .bind(s.product)
    .fetch_one(&c.db)
    .await?)
}

async fn balance(c: &Ctx, s: &Shop, pk: Uuid) -> R<i64> {
    Ok(sqlx::query_scalar(
        "SELECT COALESCE((SELECT quantity FROM stock_balances WHERE depot_id = $1 AND packaging_id = $2), 0)",
    )
    .bind(s.depot)
    .bind(pk)
    .fetch_one(&c.db)
    .await?)
}

/// Retire 30 bouteilles en autorisant le manque (stock : 24).
async fn sell_30(c: &Ctx, s: &Shop) -> R<stock_service::Removal> {
    let pk = info(c, s.bouteille).await?;
    let mut tx = c.db.begin().await?;
    let r = stock_service::remove_stock_allowing_shortage(
        &mut tx,
        &ctx(s.depot, MovementType::Sale),
        &pk,
        30,
    )
    .await?;
    tx.commit().await?;
    Ok(r)
}

#[sqlx::test]
async fn removal_with_shortage_costs_last_cump(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    let r = sell_30(&c, &s).await?;
    assert_eq!(r.shortage_base, 6);
    assert_eq!(r.value_out, Decimal::from(15000));
    assert_eq!(totals(&c, &s).await?, (-6, Decimal::from(-3000)));
    assert_eq!(balance(&c, &s, s.bouteille).await?, -6);
    assert_eq!(balance(&c, &s, s.casier).await?, 0);
    Ok(())
}

#[sqlx::test]
async fn add_stock_covers_negative_balance_by_unpacking(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    sell_30(&c, &s).await?;
    let pk = info(&c, s.casier).await?;
    let mut tx = c.db.begin().await?;
    stock_service::add_stock(
        &mut tx,
        &ctx(s.depot, MovementType::Receipt),
        &pk,
        1,
        Valuation::PerPackage(Decimal::from(13200)),
    )
    .await?;
    tx.commit().await?;
    assert_eq!(totals(&c, &s).await?, (18, Decimal::from(10200)));
    assert_eq!(balance(&c, &s, s.bouteille).await?, 18);
    assert_eq!(balance(&c, &s, s.casier).await?, 0);
    Ok(())
}

#[sqlx::test]
async fn online_remove_still_refuses_shortage(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    let pk = info(&c, s.bouteille).await?;
    let mut tx = c.db.begin().await?;
    let r = stock_service::remove_stock(&mut tx, &ctx(s.depot, MovementType::Sale), &pk, 30).await;
    assert!(matches!(r, Err(AppError::InsufficientStock(_))), "{r:?}");
    Ok(())
}

#[sqlx::test]
async fn inventory_count_accepts_negative_expected(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    sell_30(&c, &s).await?;
    let (st, inv) = c
        .call(
            Method::POST,
            &format!("/depots/{}/inventories", s.depot),
            &admin,
            Some(json!({})),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{inv}");
    let (st, v) = c
        .call(
            Method::PUT,
            &format!("/inventories/{}/counts", id_of(&inv)?),
            &admin,
            Some(json!({"lines": [{"packaging_id": s.bouteille, "counted_quantity": 0}]})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    let line = v["lines"]
        .as_array()
        .and_then(|ls| ls.first())
        .cloned()
        .unwrap_or(Value::Null);
    assert_eq!(line["expected_quantity"].as_i64(), Some(-6), "{v}");
    Ok(())
}
