//! Inventaires : ouverture unique, comptage avec théorique figé, validation des écarts, annulation.
mod common;

use std::str::FromStr;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::PgPool;

fn dec(v: &Value) -> Decimal {
    v.as_str()
        .and_then(|s| Decimal::from_str(s).ok())
        .unwrap_or(Decimal::MIN)
}

fn line<'a>(inv: &'a Value, pk: &str) -> &'a Value {
    inv["lines"]
        .as_array()
        .and_then(|a| a.iter().find(|l| l["packaging_id"] == pk))
        .unwrap_or(&Value::Null)
}

#[sqlx::test]
async fn inventory_lifecycle(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (staff_id, staff) = c.user("magasinier", Role::Staff).await?;
    let (_, d) = c
        .call(
            Method::POST,
            "/depots",
            &admin,
            Some(json!({"code": "D1", "name": "Central"})),
        )
        .await?;
    let depot = id_of(&d)?;
    c.call(
        Method::PATCH,
        &format!("/users/{staff_id}"),
        &admin,
        Some(json!({"depot_ids": [depot]})),
    )
    .await?;
    let (_, p) = c
        .call(
            Method::POST,
            "/products",
            &admin,
            Some(json!({
                "sku": "BRA", "name": "Bière", "base_unit": {"name": "bouteille"},
                "packagings": [{"name": "casier", "units_per_package": 24}]
            })),
        )
        .await?;
    let product = id_of(&p)?;
    let pk = |name: &str| -> String {
        p["packagings"]
            .as_array()
            .and_then(|a| a.iter().find(|x| x["name"] == name))
            .and_then(|x| x["id"].as_str())
            .unwrap_or_default()
            .to_string()
    };
    let (bottle, crate_) = (pk("bouteille"), pk("casier"));
    let adjust = |key: &'static str, lines: Value| {
        let (c, admin) = (&c, &admin);
        async move {
            let (st, v) = c
                .call(
                    Method::POST,
                    &format!("/depots/{depot}/stock/adjustments"),
                    admin,
                    Some(json!({"idempotency_key": key, "reason": "test", "lines": lines})),
                )
                .await?;
            assert_eq!(st, StatusCode::OK, "{v}");
            R::Ok(())
        }
    };
    // 2 casiers + 10 bouteilles = 58 bouteilles, valeur 11600 (CUMP 200).
    adjust(
        "stock-init-01",
        json!([
            {"packaging_id": crate_, "quantity": 2, "unit_cost": "4800"},
            {"packaging_id": bottle, "quantity": 10, "unit_cost": "200"}
        ]),
    )
    .await?;

    // Ouverture : Admin/Superuser, une seule à la fois.
    let url = format!("/depots/{depot}/inventories");
    let (st, _) = c.call(Method::POST, &url, &staff, Some(json!({}))).await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, inv) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(json!({"notes": "fin de mois"})),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{inv}");
    assert!(
        inv["number"]
            .as_str()
            .unwrap_or_default()
            .starts_with("D1-I")
    );
    let (st, _) = c.call(Method::POST, &url, &admin, Some(json!({}))).await?;
    assert_eq!(st, StatusCode::CONFLICT, "un seul inventaire ouvert");
    let id = id_of(&inv)?;

    // Comptage (Staff) : un casier ouvert sans enregistrement → 1 casier, 30 bouteilles.
    let counts = format!("/inventories/{id}/counts");
    let (st, _) = c
        .call(
            Method::PUT,
            &counts,
            &staff,
            Some(json!({"lines": [
                {"packaging_id": bottle, "counted_quantity": 1},
                {"packaging_id": bottle, "counted_quantity": 2}
            ]})),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "doublon");
    let (st, v) = c
        .call(
            Method::PUT,
            &counts,
            &staff,
            Some(json!({"lines": [
                {"packaging_id": crate_, "counted_quantity": 1},
                {"packaging_id": bottle, "counted_quantity": 30}
            ]})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(line(&v, &crate_)["difference"].as_i64(), Some(-1));
    assert_eq!(line(&v, &bottle)["expected_quantity"].as_i64(), Some(10));
    assert_eq!(line(&v, &bottle)["difference"].as_i64(), Some(20));

    // Mouvement pendant l'inventaire (−5 bouteilles) : n'altère pas l'écart figé.
    adjust(
        "stock-casse-01",
        json!([{"packaging_id": bottle, "quantity": -5}]),
    )
    .await?;

    let validate = format!("/inventories/{id}/validate");
    let (st, _) = c.call(Method::POST, &validate, &staff, None).await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, v) = c.call(Method::POST, &validate, &admin, None).await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["status"].as_str(), Some("validated"));
    assert!(v["opened_by_name"].is_string() && v["closed_by_name"].is_string());
    let l0 = &v["lines"][0];
    assert!(l0["product_name"].is_string() && l0["packaging_name"].is_string());
    assert!(l0["counted_by_name"].is_string() && l0["units_per_package"].is_number());
    // +20 bouteilles (4000) puis −1 casier (4800) au CUMP 200.
    assert_eq!(dec(&v["value_delta"]), Decimal::from(-800));
    assert_eq!(dec(&line(&v, &bottle)["value_delta"]), Decimal::from(4000));
    let (_, s) = c
        .call(
            Method::GET,
            &format!("/depots/{depot}/stock?product_id={product}"),
            &admin,
            None,
        )
        .await?;
    let item = &s["items"][0];
    assert_eq!(item["quantity_base"].as_i64(), Some(49));
    assert_eq!(dec(&item["stock_value"]), Decimal::from(9800));
    let mv: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM stock_movements WHERE movement_type = 'inventory'",
    )
    .fetch_one(&c.db)
    .await?;
    assert_eq!(mv, 2);

    let (st, _) = c.call(Method::POST, &validate, &admin, None).await?;
    assert_eq!(st, StatusCode::CONFLICT, "déjà validé");
    let (st, _) = c
        .call(
            Method::PUT,
            &counts,
            &staff,
            Some(json!({"lines": [
                {"packaging_id": bottle, "counted_quantity": 1}
            ]})),
        )
        .await?;
    assert_eq!(st, StatusCode::CONFLICT, "comptage après clôture");

    // Second inventaire : surplus valorisé au coût saisi (2 × 250).
    let (_, inv2) = c.call(Method::POST, &url, &admin, Some(json!({}))).await?;
    let id2 = id_of(&inv2)?;
    c.call(
        Method::PUT,
        &format!("/inventories/{id2}/counts"),
        &staff,
        Some(json!({"lines": [{"packaging_id": bottle, "counted_quantity": 27, "unit_cost": "250"}]})),
    )
    .await?;
    let (st, v) = c
        .call(
            Method::POST,
            &format!("/inventories/{id2}/validate"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(
        (st, dec(&v["value_delta"])),
        (StatusCode::OK, Decimal::from(500))
    );

    // Troisième : annulation (motif requis), aucun mouvement.
    let (_, inv3) = c.call(Method::POST, &url, &admin, Some(json!({}))).await?;
    let cancel = format!("/inventories/{}/cancel", id_of(&inv3)?);
    let (st, _) = c
        .call(Method::POST, &cancel, &admin, Some(json!({"reason": " "})))
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    let (st, v) = c
        .call(
            Method::POST,
            &cancel,
            &admin,
            Some(json!({"reason": "erreur"})),
        )
        .await?;
    assert_eq!(
        (st, v["status"].as_str()),
        (StatusCode::OK, Some("cancelled"))
    );

    let (_, list) = c
        .call(
            Method::GET,
            &format!("{url}?status=validated"),
            &staff,
            None,
        )
        .await?;
    assert_eq!(list["items"].as_array().map(Vec::len), Some(2));
    let (_, other) = c.user("autre", Role::Staff).await?;
    let (st, _) = c
        .call(Method::GET, &format!("/inventories/{id}"), &other, None)
        .await?;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let actions = c.audit_actions().await?;
    assert_eq!(
        actions
            .iter()
            .filter(|a| *a == "inventory.validate")
            .count(),
        2
    );
    assert!(actions.iter().any(|a| a == "inventory.cancel"));
    Ok(())
}
