//! Liste de stock : quantités vendues par conditionnement sur la période, nettes des retours.
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn list_reports_sold_net_of_returns(db: PgPool) -> R {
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
    let (_, p) = c
        .call(
            Method::POST,
            "/products",
            &admin,
            Some(json!({
                "sku": "SOD", "name": "Soda",
                "base_unit": {"name": "bouteille", "price_retail": "650"}
            })),
        )
        .await?;
    let pk = p["packagings"][0]["id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let (st, _) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/stock/adjustments"),
            &admin,
            Some(json!({
                "idempotency_key": "stock-init-01", "reason": "init",
                "lines": [{"packaging_id": pk, "quantity": 100, "unit_cost": "400"}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::OK);

    // Vente de 3 bouteilles, puis retour de 1 : vendu net = 2.
    let (st, sale) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/sales"),
            &admin,
            Some(json!({"customer_id": common::WALK_IN,
                "idempotency_key": "vente-0001",
                "lines": [{"packaging_id": pk, "quantity": 3}],
                "payments": [{"method": "card", "amount": "1950"}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{sale}");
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
                "idempotency_key": "retour-0001", "reason": "casse", "refund_method": "other",
                "lines": [{"sale_line_id": line, "quantity": 1}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{ret}");

    let (st, list) = c
        .call(Method::GET, &format!("/depots/{depot}/stock"), &admin, None)
        .await?;
    assert_eq!(st, StatusCode::OK, "{list}");
    assert_eq!(
        list["items"][0]["sold"],
        json!([{"packaging_id": pk, "name": "bouteille", "units_per_package": 1, "quantity": 2}])
    );
    Ok(())
}

#[sqlx::test]
async fn list_sorts_by_last_update(db: PgPool) -> R {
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
    // Deux produits : « Bière » (A, mise à jour en premier) puis « Soda » (B, en dernier).
    for (sku, name, key) in [
        ("BRA", "Bière", "stock-init-a"),
        ("SOD", "Soda", "stock-init-b"),
    ] {
        let (_, p) = c
            .call(
                Method::POST,
                "/products",
                &admin,
                Some(json!({"sku": sku, "name": name, "base_unit": {"name": "bouteille"}})),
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
                &admin,
                Some(json!({
                    "idempotency_key": key, "reason": "init",
                    "lines": [{"packaging_id": pk, "quantity": 10, "unit_cost": "400"}]
                })),
            )
            .await?;
        assert_eq!(st, StatusCode::OK, "{body}");
    }
    let names = |v: &serde_json::Value| -> Vec<String> {
        v["items"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|i| i["name"].as_str().unwrap_or_default().to_string())
                    .collect()
            })
            .unwrap_or_default()
    };
    let url = format!("/depots/{depot}/stock");
    let (st, desc) = c
        .call(
            Method::GET,
            &format!("{url}?sort=updated_desc"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{desc}");
    assert_eq!(names(&desc), vec!["Soda", "Bière"]);
    let (_, asc) = c
        .call(
            Method::GET,
            &format!("{url}?sort=updated_asc"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(names(&asc), vec!["Bière", "Soda"]);
    let (_, by_name) = c.call(Method::GET, &url, &admin, None).await?;
    assert_eq!(names(&by_name), vec!["Bière", "Soda"]);
    let (st, _) = c
        .call(Method::GET, &format!("{url}?sort=nimporte"), &admin, None)
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    Ok(())
}
