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

/// Somme des valeurs du journal = valeur du stock (aucune valeur perdue ni créée).
async fn ledger_matches(c: &Ctx, s: &Shop) -> R {
    let sum: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(value_delta), 0) FROM stock_movements WHERE depot_id = $1 AND product_id = $2",
    )
    .bind(s.depot)
    .bind(s.product)
    .fetch_one(&c.db)
    .await?;
    assert_eq!(sum, totals(c, s).await?.1);
    Ok(())
}

async fn add_bottles(c: &Ctx, s: &Shop, qty: i64, unit: i64) -> R<()> {
    let pk = info(c, s.bouteille).await?;
    let mut tx = c.db.begin().await?;
    stock_service::add_stock(
        &mut tx,
        &ctx(s.depot, MovementType::Receipt),
        &pk,
        qty,
        Valuation::PerPackage(Decimal::from(unit)),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

#[sqlx::test]
async fn entry_landing_at_zero_at_other_cost(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    sell_30(&c, &s).await?; // −6 bouteilles, −3 000 (CUMP 500)
    add_bottles(&c, &s, 6, 600).await?;
    assert_eq!(totals(&c, &s).await?, (0, Decimal::ZERO));
    ledger_matches(&c, &s).await
}

#[sqlx::test]
async fn entry_staying_negative_at_higher_cost(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    sell_30(&c, &s).await?;
    sell_30(&c, &s).await?; // −36 bouteilles, −18 000
    let pk = info(&c, s.casier).await?;
    let mut tx = c.db.begin().await?;
    stock_service::add_stock(
        &mut tx,
        &ctx(s.depot, MovementType::Receipt),
        &pk,
        1,
        Valuation::PerPackage(Decimal::from(24000)),
    )
    .await?;
    tx.commit().await?;
    let (q, v) = totals(&c, &s).await?;
    assert_eq!(q, -12);
    assert!(v <= Decimal::ZERO, "valeur {v} pour un stock négatif");
    ledger_matches(&c, &s).await
}

#[sqlx::test]
async fn entry_at_zero_with_inexact_cump_leaves_no_residue(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    // 24 bouteilles à 12 000 + 1 à 100 → CUMP 12 100 / 25 = 484 ; vendre 30 → −5.
    add_bottles(&c, &s, 1, 100).await?;
    // CUMP non décimal fini : 3 bouteilles à 100 de plus → 12 400 / 28.
    add_bottles(&c, &s, 3, 100).await?;
    let pk = info(&c, s.bouteille).await?;
    let mut tx = c.db.begin().await?;
    stock_service::remove_stock_allowing_shortage(
        &mut tx,
        &ctx(s.depot, MovementType::Sale),
        &pk,
        31,
    )
    .await?;
    tx.commit().await?;
    let (q, _) = totals(&c, &s).await?;
    assert_eq!(q, -3);
    // Entrée au CUMP courant (même coût) : retour exact à zéro.
    let mut tx = c.db.begin().await?;
    stock_service::add_stock(
        &mut tx,
        &ctx(s.depot, MovementType::Inventory),
        &pk,
        3,
        Valuation::CurrentAverage,
    )
    .await?;
    tx.commit().await?;
    assert_eq!(totals(&c, &s).await?, (0, Decimal::ZERO));
    ledger_matches(&c, &s).await
}

#[sqlx::test]
async fn negative_packaging_behind_positive_total_is_flagged(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    // 1 casier → 24 bouteilles détaillées (+ 9) : 33 bouteilles, 0 casier.
    let bt = info(&c, s.bouteille).await?;
    let mut tx = c.db.begin().await?;
    stock_service::remove_stock_allowing_shortage(
        &mut tx,
        &ctx(s.depot, MovementType::Sale),
        &bt,
        1,
    )
    .await?;
    tx.commit().await?;
    add_bottles(&c, &s, 10, 500).await?;
    // Casier vendu hors ligne : casier −1, bouteilles +33, total +9.
    let cs = info(&c, s.casier).await?;
    let mut tx = c.db.begin().await?;
    stock_service::remove_stock_allowing_shortage(
        &mut tx,
        &ctx(s.depot, MovementType::Sale),
        &cs,
        1,
    )
    .await?;
    tx.commit().await?;
    assert_eq!(balance(&c, &s, s.casier).await?, -1);
    assert_eq!(totals(&c, &s).await?.0, 9);
    let uri = format!("/depots/{}/stock?negative_only=true", s.depot);
    let (st, v) = c.call(Method::GET, &uri, &admin, None).await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["items"][0]["to_regularize"], true, "{v}");
    let (_, d) = c
        .call(
            Method::GET,
            &format!("/depots/{}/dashboard", s.depot),
            &admin,
            None,
        )
        .await?;
    assert_eq!(d["stock"]["to_regularize"], 1, "{d}");
    Ok(())
}
