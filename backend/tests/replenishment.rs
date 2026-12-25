//! Prévision de réapprovisionnement : ventes nettes des 90 derniers jours comparées au stock.
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

/// Crée un produit avec un stock initial de `quantity` bouteilles ; renvoie l'id du conditionnement.
async fn product_with_stock(
    c: &Ctx,
    admin: &str,
    depot: uuid::Uuid,
    sku: &str,
    name: &str,
    quantity: i64,
) -> R<(uuid::Uuid, String)> {
    let (_, p) = c
        .call(
            Method::POST,
            "/products",
            admin,
            Some(json!({
                "sku": sku, "name": name,
                "base_unit": {"name": "bouteille", "price_retail": "650"}
            })),
        )
        .await?;
    let pk = p["packagings"][0]["id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let (st, body) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/stock/adjustments"),
            admin,
            Some(json!({
                "idempotency_key": format!("init-{sku}"), "reason": "init",
                "lines": [{"packaging_id": pk, "quantity": quantity, "unit_cost": "400"}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{body}");
    Ok((id_of(&p)?, pk))
}

async fn sell(c: &Ctx, admin: &str, depot: uuid::Uuid, pk: &str, key: &str, qty: i64) -> R<Value> {
    let (st, sale) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/sales"),
            admin,
            Some(json!({
                "customer_id": common::WALK_IN,
                "idempotency_key": key,
                "lines": [{"packaging_id": pk, "quantity": qty}],
                "payments": [{"method": "card", "amount": (650 * qty).to_string()}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{sale}");
    Ok(sale)
}

#[sqlx::test]
async fn replenishment_flags_products_that_run_out_within_horizon(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, d) = c
        .call(
            Method::POST,
            "/depots",
            &admin,
            Some(json!({"code": "D1", "name": "Central"})),
        )
        .await?;
    let depot = id_of(&d)?;

    // « Soda » : 100 en stock, 3 vendues, 1 retournée → vendu net 2, stock 98.
    let (_, soda_pk) = product_with_stock(&c, &admin, depot, "SOD", "Soda", 100).await?;
    let sale = sell(&c, &admin, depot, &soda_pk, "vente-soda-01", 3).await?;
    let sale_id = id_of(&sale)?;
    let line = sale["lines"][0]["id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let (st, ret) = c
        .call(
            Method::POST,
            &format!("/sales/{sale_id}/returns"),
            &admin,
            Some(json!({
                "idempotency_key": "retour-soda-01", "reason": "casse", "refund_method": "other",
                "lines": [{"sale_line_id": line, "quantity": 1}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{ret}");

    // « Bière » : 3 en stock, 2 vendues → vendu net 2, stock 1.
    let (_, biere_pk) = product_with_stock(&c, &admin, depot, "BRA", "Bière", 3).await?;
    sell(&c, &admin, depot, &biere_pk, "vente-biere-01", 2).await?;

    // Horizon 30 jours : 1 × 90 < 2 × 30 ? non → rien à commander.
    let (st, rep) = c
        .call(
            Method::GET,
            &format!("/depots/{depot}/stock/replenishment?horizon_days=30"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{rep}");
    assert_eq!(rep["window_days"], 90);
    assert_eq!(rep["horizon_days"], 30);
    assert_eq!(rep["items"][0]["name"], "Bière");
    assert_eq!(rep["items"][0]["sold_base"], 2);
    assert_eq!(rep["items"][0]["current_base"], 1);
    assert_eq!(rep["items"][0]["needs_reorder"], false);
    assert_eq!(rep["items"][1]["name"], "Soda");
    assert_eq!(rep["items"][1]["sold_base"], 2);
    assert_eq!(rep["items"][1]["current_base"], 98);

    // Horizon 60 jours : 1 × 90 < 2 × 60 → Bière à commander ; Soda (98 × 90) non.
    let (st, rep) = c
        .call(
            Method::GET,
            &format!("/depots/{depot}/stock/replenishment?horizon_days=60"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{rep}");
    assert_eq!(rep["items"][0]["name"], "Bière");
    assert_eq!(rep["items"][0]["needs_reorder"], true);
    assert_eq!(rep["items"][1]["name"], "Soda");
    assert_eq!(rep["items"][1]["needs_reorder"], false);

    // Filtre produit.
    let pid = c
        .call(Method::GET, &format!("/depots/{depot}/stock"), &admin, None)
        .await?
        .1["items"]
        .as_array()
        .and_then(|a| a.iter().find(|i| i["name"] == "Bière"))
        .map(|i| i["product_id"].clone())
        .unwrap_or(Value::Null);
    let (st, one) = c
        .call(
            Method::GET,
            &format!(
                "/depots/{depot}/stock/replenishment?product_id={}",
                pid.as_str().unwrap_or_default()
            ),
            &admin,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{one}");
    assert_eq!(one["items"].as_array().map(Vec::len), Some(1));
    Ok(())
}

#[sqlx::test]
async fn replenishment_rejects_bad_horizon(db: PgPool) -> R {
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
    let depot = id_of(&d)?;
    for h in ["0", "366"] {
        let (st, body) = c
            .call(
                Method::GET,
                &format!("/depots/{depot}/stock/replenishment?horizon_days={h}"),
                &admin,
                None,
            )
            .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{body}");
    }
    Ok(())
}

#[sqlx::test]
async fn replenishment_lists_packagings_largest_first(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, d) = c
        .call(
            Method::POST,
            "/depots",
            &admin,
            Some(json!({"code": "D1", "name": "Central"})),
        )
        .await?;
    let depot = id_of(&d)?;

    // « Cannette » : base cannette, pack de 6, carton de 12 ; le carton est vendu.
    let (_, p) = c
        .call(
            Method::POST,
            "/products",
            &admin,
            Some(json!({
                "sku": "CAN", "name": "Cannette",
                "base_unit": {"name": "cannette", "price_retail": "300"},
                "packagings": [
                    {"name": "pack", "units_per_package": 6},
                    {"name": "carton", "units_per_package": 12}
                ]
            })),
        )
        .await?;
    let base = p["packagings"]
        .as_array()
        .and_then(|a| a.iter().find(|k| k["is_base"] == true))
        .and_then(|k| k["id"].as_str())
        .unwrap_or_default()
        .to_string();
    let (st, body) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/stock/adjustments"),
            &admin,
            Some(json!({
                "idempotency_key": "init-can", "reason": "init",
                "lines": [{"packaging_id": base, "quantity": 30, "unit_cost": "100"}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{body}");
    let (st, sale) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/sales"),
            &admin,
            Some(json!({
                "customer_id": common::WALK_IN,
                "idempotency_key": "vente-can-01",
                "lines": [{"packaging_id": base, "quantity": 4}],
                "payments": [{"method": "card", "amount": "1200"}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{sale}");

    let (st, rep) = c
        .call(
            Method::GET,
            &format!("/depots/{depot}/stock/replenishment"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{rep}");
    let names: Vec<&str> = rep["items"][0]["packagings"]
        .as_array()
        .map(|a| a.iter().filter_map(|k| k["name"].as_str()).collect())
        .unwrap_or_default();
    assert_eq!(names, vec!["carton", "pack", "cannette"]);
    assert_eq!(rep["items"][0]["packagings"][0]["units_per_package"], 12);
    assert_eq!(rep["items"][0]["packagings"][2]["is_base"], true);
    Ok(())
}
