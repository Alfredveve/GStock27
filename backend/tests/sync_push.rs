//! Envoi groupé des ventes hors ligne (`POST /depots/{depot_id}/sync/push`) : statut par
//! vente, stock négatif, idempotence (y compris vente tentée en ligne), rejets.
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

struct Shop {
    depot: Uuid,
    product: String,
    bouteille: String,
}

/// Dépôt D1, bière (bouteille 650 détail, casier 24), stock 2 casiers à 12 000 (CUMP 500),
/// caisse de l'admin ouverte.
async fn shop(c: &Ctx, admin: &str) -> R<Shop> {
    let (_, d) = c
        .call(
            Method::POST,
            "/depots",
            admin,
            Some(json!({"code": "D1", "name": "Central"})),
        )
        .await?;
    let depot = id_of(&d)?;
    let (_, p) = c
        .call(Method::POST, "/products", admin, Some(json!({
            "sku": "BRA", "name": "Bière",
            "base_unit": {"name": "bouteille", "price_retail": "650"},
            "packagings": [{"name": "casier", "units_per_package": 24, "price_wholesale": "14400"}]
        })))
        .await?;
    let pk = |i: usize| {
        p["packagings"][i]["id"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    };
    let shop = Shop {
        depot,
        product: p["id"].as_str().unwrap_or_default().to_string(),
        bouteille: pk(0),
    };
    let (st, r) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/stock/adjustments"),
            admin,
            Some(json!({
                "idempotency_key": "stock-init-01", "reason": "stock initial",
                "lines": [{"packaging_id": pk(1), "quantity": 2, "unit_cost": "12000"}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{r}");
    let (st, s) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/cash-sessions"),
            admin,
            Some(json!({"opening_float": "0"})),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{s}");
    Ok(shop)
}

fn op(id: Uuid, offline_ref: &str, lines: Value, payments: Value) -> Value {
    json!({
        "operation_id": id,
        "kind": "sale",
        "client_created_at": "2026-12-11T10:42:05Z",
        "offline_ref": offline_ref,
        "sale": {"customer_id": common::WALK_IN, "price_type": "retail", "lines": lines, "payments": payments}
    })
}

fn bottles(s: &Shop, n: i64) -> Value {
    json!([{"packaging_id": s.bouteille, "quantity": n, "unit_price": "650"}])
}

fn cash(amount: &str) -> Value {
    json!([{"method": "cash", "amount": amount}])
}

async fn push(c: &Ctx, token: &str, s: &Shop, ops: Vec<Value>) -> R<(StatusCode, Value)> {
    c.call(
        Method::POST,
        &format!("/depots/{}/sync/push", s.depot),
        token,
        Some(json!({ "operations": ops })),
    )
    .await
}

fn result(v: &Value, i: usize) -> &Value {
    &v["results"][i]
}

async fn sale_count(c: &Ctx) -> R<i64> {
    Ok(sqlx::query_scalar("SELECT count(*) FROM sales")
        .fetch_one(&c.db)
        .await?)
}

#[sqlx::test]
async fn push_applies_offline_sale(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    let (st, v) = push(
        &c,
        &admin,
        &s,
        vec![op(
            Uuid::new_v4(),
            "HL-CAISSE1-0001",
            bottles(&s, 2),
            cash("1300"),
        )],
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    let r = result(&v, 0);
    assert_eq!(r["status"], "applied", "{v}");
    assert!(r["number"].as_str().unwrap_or_default().starts_with("D1-V"));
    let sale_id = r["sale_id"].as_str().ok_or("sale_id")?;
    let (st, sale) = c
        .call(Method::GET, &format!("/sales/{sale_id}"), &admin, None)
        .await?;
    assert_eq!(st, StatusCode::OK, "{sale}");
    assert_eq!(sale["is_offline"], true);
    assert_eq!(sale["offline_ref"], "HL-CAISSE1-0001");
    let (_, cs) = c
        .call(Method::GET, "/cash-sessions/current", &admin, None)
        .await?;
    assert_eq!(cs["current_cash"], "1300", "{cs}");
    Ok(())
}

#[sqlx::test]
async fn push_shortage_goes_negative(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    let (_, v) = push(
        &c,
        &admin,
        &s,
        vec![op(
            Uuid::new_v4(),
            "HL-1-0001",
            bottles(&s, 60),
            cash("39000"),
        )],
    )
    .await?;
    let r = result(&v, 0);
    assert_eq!(r["status"], "applied_with_shortage", "{v}");
    assert_eq!(r["shortages"][0]["missing_base"], 12, "{v}");
    assert_eq!(r["shortages"][0]["product_id"], s.product.as_str());
    let (_, st) = c
        .call(
            Method::GET,
            &format!("/depots/{}/stock?product_id={}", s.depot, s.product),
            &admin,
            None,
        )
        .await?;
    assert_eq!(st["items"][0]["quantity_base"], -12, "{st}");
    Ok(())
}

#[sqlx::test]
async fn push_is_idempotent(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    let id = Uuid::new_v4();
    let batch = || vec![op(id, "HL-1-0001", bottles(&s, 2), cash("1300"))];
    let (_, a) = push(&c, &admin, &s, batch()).await?;
    let (st, b) = push(&c, &admin, &s, batch()).await?;
    assert_eq!(st, StatusCode::OK, "{b}");
    assert_eq!(result(&b, 0)["status"], "applied", "{b}");
    assert_eq!(result(&a, 0)["sale_id"], result(&b, 0)["sale_id"]);
    assert_eq!(sale_count(&c).await?, 1);
    Ok(())
}

#[sqlx::test]
async fn push_replays_online_sale_with_same_key(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    let k = Uuid::new_v4();
    let (st, online) = c
        .call(
            Method::POST,
            &format!("/depots/{}/sales", s.depot),
            &admin,
            Some(json!({"customer_id": common::WALK_IN,
                "idempotency_key": k.to_string(),
                "lines": [{"packaging_id": s.bouteille, "quantity": 2}],
                "payments": [{"method": "cash", "amount": "1300"}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{online}");
    let (_, v) = push(
        &c,
        &admin,
        &s,
        vec![op(k, "HL-1-0001", bottles(&s, 2), cash("1300"))],
    )
    .await?;
    assert_eq!(result(&v, 0)["status"], "applied", "{v}");
    assert_eq!(result(&v, 0)["sale_id"], online["id"]);
    assert_eq!(sale_count(&c).await?, 1);
    Ok(())
}

#[sqlx::test]
async fn push_rejects_credit(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    let (_, v) = push(
        &c,
        &admin,
        &s,
        vec![op(
            Uuid::new_v4(),
            "HL-1-0001",
            bottles(&s, 2),
            json!([{"method": "credit", "amount": "1300"}]),
        )],
    )
    .await?;
    let r = result(&v, 0);
    assert_eq!(r["status"], "rejected", "{v}");
    assert_eq!(r["error"]["code"], "CREDIT_OFFLINE_FORBIDDEN");
    assert_eq!(r["error"]["retryable"], false);
    Ok(())
}

#[sqlx::test]
async fn push_rejects_without_cash_session(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    let (_, cs) = c
        .call(Method::GET, "/cash-sessions/current", &admin, None)
        .await?;
    let (st, closed) = c
        .call(
            Method::POST,
            &format!("/cash-sessions/{}/close", id_of(&cs)?),
            &admin,
            Some(json!({"counted_cash": "0"})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{closed}");
    let (_, v) = push(
        &c,
        &admin,
        &s,
        vec![op(
            Uuid::new_v4(),
            "HL-1-0001",
            bottles(&s, 2),
            cash("1300"),
        )],
    )
    .await?;
    let r = result(&v, 0);
    assert_eq!(r["status"], "rejected", "{v}");
    assert_eq!(r["error"]["code"], "CASH_SESSION_REQUIRED");
    assert_eq!(r["error"]["retryable"], true);
    assert_eq!(sale_count(&c).await?, 0);
    Ok(())
}

#[sqlx::test]
async fn push_isolates_failures_in_batch(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    let (_, v) = push(
        &c,
        &admin,
        &s,
        vec![
            op(Uuid::new_v4(), "HL-1-0001", bottles(&s, 1), cash("650")),
            op(
                Uuid::new_v4(),
                "HL-1-0002",
                bottles(&s, 1),
                json!([{"method": "credit", "amount": "650"}]),
            ),
            op(Uuid::new_v4(), "HL-1-0003", bottles(&s, 1), cash("650")),
        ],
    )
    .await?;
    let statuses: Vec<&str> = v["results"]
        .as_array()
        .ok_or("results")?
        .iter()
        .map(|r| r["status"].as_str().unwrap_or_default())
        .collect();
    assert_eq!(statuses, ["applied", "rejected", "applied"], "{v}");
    assert_eq!(sale_count(&c).await?, 2);
    Ok(())
}

#[sqlx::test]
async fn push_rejects_batch_over_50(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    let ops = (0..51)
        .map(|i| {
            op(
                Uuid::new_v4(),
                &format!("HL-1-{i:04}"),
                bottles(&s, 1),
                cash("650"),
            )
        })
        .collect();
    let (st, v) = push(&c, &admin, &s, ops).await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "{v}");
    let (st, v) = push(&c, &admin, &s, vec![]).await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "{v}");
    Ok(())
}

#[sqlx::test]
async fn push_uses_authenticated_seller(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (seller_id, seller) = c.user("caissier", Role::Staff).await?;
    let s = shop(&c, &admin).await?;
    c.call(
        Method::PATCH,
        &format!("/users/{seller_id}"),
        &admin,
        Some(json!({"depot_ids": [s.depot]})),
    )
    .await?;
    let (st, cs) = c
        .call(
            Method::POST,
            &format!("/depots/{}/cash-sessions", s.depot),
            &seller,
            Some(json!({"opening_float": "0"})),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{cs}");
    let (_, v) = push(
        &c,
        &seller,
        &s,
        vec![op(Uuid::new_v4(), "HL-1-0001", bottles(&s, 1), cash("650"))],
    )
    .await?;
    assert_eq!(result(&v, 0)["status"], "applied", "{v}");
    let seller_of: Uuid = sqlx::query_scalar("SELECT seller_id FROM sales")
        .fetch_one(&c.db)
        .await?;
    assert_eq!(seller_of, seller_id);
    Ok(())
}

#[sqlx::test]
async fn online_sale_still_refuses_shortage(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    let (st, v) = c
        .call(
            Method::POST,
            &format!("/depots/{}/sales", s.depot),
            &admin,
            Some(json!({"customer_id": common::WALK_IN,
                "idempotency_key": "vente-en-ligne-01",
                "lines": [{"packaging_id": s.bouteille, "quantity": 60}],
                "payments": [{"method": "cash", "amount": "39000"}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "{v}");
    assert_eq!(v["error"]["code"], "INSUFFICIENT_STOCK");
    Ok(())
}

/// Prix détail de la bouteille passé à 700.
async fn reprice(c: &Ctx, admin: &str, s: &Shop) -> R {
    let (st, v) = c
        .call(
            Method::PATCH,
            &format!("/products/{}/packagings/{}", s.product, s.bouteille),
            admin,
            Some(json!({"price_retail": "700"})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    Ok(())
}

#[sqlx::test]
async fn push_accepts_recent_old_price(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    reprice(&c, &admin, &s).await?;
    let (_, v) = push(
        &c,
        &admin,
        &s,
        vec![op(
            Uuid::new_v4(),
            "HL-1-0001",
            bottles(&s, 2),
            cash("1300"),
        )],
    )
    .await?;
    let r = result(&v, 0);
    assert_eq!(r["status"], "applied", "{v}");
    assert_eq!(r["price_mismatches"], json!([s.bouteille]), "{v}");
    let (price, mismatch): (rust_decimal::Decimal, bool) =
        sqlx::query_as("SELECT unit_price, price_mismatch FROM sale_lines")
            .fetch_one(&c.db)
            .await?;
    assert_eq!((price, mismatch), (rust_decimal::Decimal::from(650), true));
    Ok(())
}

#[sqlx::test]
async fn push_rejects_unknown_price(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    let lines = json!([{"packaging_id": s.bouteille, "quantity": 2, "unit_price": "100"}]);
    let (_, v) = push(
        &c,
        &admin,
        &s,
        vec![op(Uuid::new_v4(), "HL-1-0001", lines, cash("200"))],
    )
    .await?;
    let r = result(&v, 0);
    assert_eq!(r["status"], "rejected", "{v}");
    assert_eq!(r["error"]["code"], "PRICE_UNKNOWN");
    assert_eq!(r["error"]["retryable"], false);
    Ok(())
}

#[sqlx::test]
async fn push_rejects_price_older_than_36h(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    reprice(&c, &admin, &s).await?;
    sqlx::query(
        "UPDATE packaging_price_history SET valid_from = now() - interval '40 hours', \
                valid_to = now() - interval '37 hours' WHERE valid_to IS NOT NULL",
    )
    .execute(&c.db)
    .await?;
    let (_, v) = push(
        &c,
        &admin,
        &s,
        vec![op(
            Uuid::new_v4(),
            "HL-1-0001",
            bottles(&s, 2),
            cash("1300"),
        )],
    )
    .await?;
    let r = result(&v, 0);
    assert_eq!(r["status"], "rejected", "{v}");
    assert_eq!(r["error"]["code"], "PRICE_UNKNOWN");
    Ok(())
}

/// Vente hors ligne de 60 bouteilles (stock 48) : produit à régulariser (−12).
async fn oversell(c: &Ctx, admin: &str, s: &Shop) -> R<Value> {
    let (_, v) = push(
        c,
        admin,
        s,
        vec![op(
            Uuid::new_v4(),
            "HL-1-0001",
            bottles(s, 60),
            cash("39000"),
        )],
    )
    .await?;
    assert_eq!(result(&v, 0)["status"], "applied_with_shortage", "{v}");
    Ok(v)
}

#[sqlx::test]
async fn stock_negative_only_filter(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    let uri = format!("/depots/{}/stock?negative_only=true", s.depot);
    let (st, v) = c.call(Method::GET, &uri, &admin, None).await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["items"].as_array().map(Vec::len), Some(0), "{v}");
    oversell(&c, &admin, &s).await?;
    let (_, v) = c.call(Method::GET, &uri, &admin, None).await?;
    let items = v["items"].as_array().ok_or("items")?;
    assert_eq!(items.len(), 1, "{v}");
    assert_eq!(items[0]["to_regularize"], true);
    assert_eq!(items[0]["avg_cost"], Value::Null);
    assert_eq!(items[0]["balances"][0]["quantity"], -12, "{v}");
    Ok(())
}

#[sqlx::test]
async fn dashboard_counts_to_regularize(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    oversell(&c, &admin, &s).await?;
    let (st, v) = c
        .call(
            Method::GET,
            &format!("/depots/{}/dashboard", s.depot),
            &admin,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["stock"]["to_regularize"], 1, "{v}");
    Ok(())
}

#[sqlx::test]
async fn sale_detail_shows_offline_fields(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    let v = oversell(&c, &admin, &s).await?;
    let id = result(&v, 0)["sale_id"].as_str().ok_or("sale_id")?;
    let (_, sale) = c
        .call(Method::GET, &format!("/sales/{id}"), &admin, None)
        .await?;
    assert_eq!(sale["client_created_at"], "2026-12-11T10:42:05Z", "{sale}");
    assert_eq!(sale["lines"][0]["shortage_base"], 12);
    assert_eq!(sale["lines"][0]["price_mismatch"], false);
    Ok(())
}

#[sqlx::test]
async fn sales_search_by_offline_ref(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    oversell(&c, &admin, &s).await?;
    let (st, v) = c
        .call(
            Method::GET,
            &format!("/depots/{}/sales?q=hl-1-0001", s.depot),
            &admin,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    let items = v["items"].as_array().ok_or("items")?;
    assert_eq!(items.len(), 1, "{v}");
    assert_eq!(items[0]["offline_ref"], "HL-1-0001");
    Ok(())
}

/// Entrée de 12 bouteilles à 600 (≠ CUMP 500) : le stock revient exactement à zéro.
async fn refill_12(c: &Ctx, admin: &str, s: &Shop) -> R {
    let (st, r) = c
        .call(
            Method::POST,
            &format!("/depots/{}/stock/adjustments", s.depot),
            admin,
            Some(json!({
                "idempotency_key": "refill-12-01", "reason": "réception tardive",
                "lines": [{"packaging_id": s.bouteille, "quantity": 12, "unit_cost": "600"}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{r}");
    Ok(())
}

async fn stock_totals(c: &Ctx, s: &Shop) -> R<(i64, Decimal)> {
    Ok(
        sqlx::query_as("SELECT quantity_base, stock_value FROM stock_items WHERE depot_id = $1")
            .bind(s.depot)
            .fetch_one(&c.db)
            .await?,
    )
}

#[sqlx::test]
async fn offline_sale_cancel_after_entry(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    let v = oversell(&c, &admin, &s).await?; // 60 vendues, 48 en stock : coût 30 000
    refill_12(&c, &admin, &s).await?;
    assert_eq!(stock_totals(&c, &s).await?, (0, Decimal::ZERO));
    let id = result(&v, 0)["sale_id"].as_str().ok_or("sale_id")?;
    let (st, r) = c
        .call(
            Method::POST,
            &format!("/sales/{id}/cancel"),
            &admin,
            Some(json!({"reason": "erreur de saisie"})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{r}");
    assert_eq!(stock_totals(&c, &s).await?, (60, Decimal::from(30000)));
    Ok(())
}

#[sqlx::test]
async fn offline_sale_return_after_entry(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    let v = oversell(&c, &admin, &s).await?;
    refill_12(&c, &admin, &s).await?;
    let id = result(&v, 0)["sale_id"].as_str().ok_or("sale_id")?;
    let (_, sale) = c
        .call(Method::GET, &format!("/sales/{id}"), &admin, None)
        .await?;
    let line = sale["lines"][0]["id"].as_str().ok_or("line")?;
    let (st, r) = c
        .call(
            Method::POST,
            &format!("/sales/{id}/returns"),
            &admin,
            Some(json!({
                "idempotency_key": "ret-offline-01", "reason": "client mécontent",
                "refund_method": "cash",
                "lines": [{"sale_line_id": line, "quantity": 10, "restock": true}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{r}");
    assert_eq!(stock_totals(&c, &s).await?, (10, Decimal::from(5000)));
    Ok(())
}

async fn rejection_logs(c: &Ctx) -> R<Vec<Value>> {
    Ok(sqlx::query_scalar(
        "SELECT new_values FROM audit_logs WHERE action = 'sale.offline_rejected' ORDER BY created_at",
    )
    .fetch_all(&c.db)
    .await?)
}

#[sqlx::test]
async fn final_rejection_is_audited_for_managers(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    let id = Uuid::new_v4();
    push(
        &c,
        &admin,
        &s,
        vec![op(
            id,
            "HL-1-0007",
            bottles(&s, 2),
            json!([{"method": "credit", "amount": "1300"}]),
        )],
    )
    .await?;
    let logs = rejection_logs(&c).await?;
    assert_eq!(logs.len(), 1, "{logs:?}");
    assert_eq!(logs[0]["offline_ref"], "HL-1-0007");
    assert_eq!(logs[0]["error_code"], "CREDIT_OFFLINE_FORBIDDEN");
    assert_eq!(logs[0]["sale"]["payments"][0]["amount"], "1300");
    let (st, v) = c
        .call(Method::GET, "/audit-logs?category=sale", &admin, None)
        .await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert!(v.to_string().contains("sale.offline_rejected"), "{v}");
    Ok(())
}

#[sqlx::test]
async fn retryable_rejection_is_not_audited(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    let (_, cs) = c
        .call(Method::GET, "/cash-sessions/current", &admin, None)
        .await?;
    c.call(
        Method::POST,
        &format!("/cash-sessions/{}/close", id_of(&cs)?),
        &admin,
        Some(json!({"counted_cash": "0"})),
    )
    .await?;
    push(
        &c,
        &admin,
        &s,
        vec![op(
            Uuid::new_v4(),
            "HL-1-0001",
            bottles(&s, 2),
            cash("1300"),
        )],
    )
    .await?;
    assert!(rejection_logs(&c).await?.is_empty());
    Ok(())
}
