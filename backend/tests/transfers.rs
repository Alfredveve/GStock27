//! Transferts entre dépôts : déconditionnement à la source, valeur exacte conservée, droits.
mod common;

use std::str::FromStr;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

struct Setup {
    d1: Uuid,
    d2: Uuid,
    product: Uuid,
    bottle: String,
    crate_: String,
}

/// D1 : 2 casiers de 24 à 4800 (valeur 9600, CUMP 200 / bouteille). D2 : vide.
async fn setup(c: &Ctx, admin: &str) -> R<Setup> {
    let mut depots = Vec::new();
    for code in ["D1", "D2"] {
        let (_, d) = c
            .call(
                Method::POST,
                "/depots",
                admin,
                Some(json!({"code": code, "name": code})),
            )
            .await?;
        depots.push(id_of(&d)?);
    }
    let (st, p) = c
        .call(
            Method::POST,
            "/products",
            admin,
            Some(json!({
                "sku": "BRA", "name": "Bière", "base_unit": {"name": "bouteille"},
                "packagings": [{"name": "casier", "units_per_package": 24}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{p}");
    let pk = |name: &str| -> String {
        p["packagings"]
            .as_array()
            .and_then(|a| a.iter().find(|x| x["name"] == name))
            .and_then(|x| x["id"].as_str())
            .unwrap_or_default()
            .to_string()
    };
    let s = Setup {
        d1: depots[0],
        d2: depots[1],
        product: id_of(&p)?,
        bottle: pk("bouteille"),
        crate_: pk("casier"),
    };
    let (st, v) = c
        .call(
            Method::POST,
            &format!("/depots/{}/stock/adjustments", s.d1),
            admin,
            Some(json!({
                "idempotency_key": "stock-init-01", "reason": "init",
                "lines": [{"packaging_id": s.crate_, "quantity": 2, "unit_cost": "4800"}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    Ok(s)
}

fn transfer(key: &str, dest: Uuid, pk: &str, qty: i64) -> Value {
    json!({"idempotency_key": key, "dest_depot_id": dest, "notes": "camion 1",
           "lines": [{"packaging_id": pk, "quantity": qty}]})
}

async fn stock(c: &Ctx, token: &str, depot: Uuid, product: Uuid) -> R<Value> {
    let (_, v) = c
        .call(
            Method::GET,
            &format!("/depots/{depot}/stock?product_id={product}"),
            token,
            None,
        )
        .await?;
    Ok(v["items"][0].clone())
}

fn dec(v: &Value) -> Decimal {
    v.as_str()
        .and_then(|s| Decimal::from_str(s).ok())
        .unwrap_or(Decimal::MIN)
}

#[sqlx::test]
async fn transfer_unpacks_and_keeps_value(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = setup(&c, &admin).await?;
    let url = format!("/depots/{}/transfers", s.d1);

    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(transfer("trf-0000001", s.d1, &s.bottle, 1)),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "même dépôt");
    let (st, e) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(transfer("trf-0000002", s.d2, &s.bottle, 49)),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "stock insuffisant : {e}");
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM stock_transfers")
        .fetch_one(&c.db)
        .await?;
    assert_eq!(n, 0, "rollback complet");

    // 30 bouteilles : 2 casiers ouverts à la source, 18 bouteilles restent.
    let body = transfer("trf-0000003", s.d2, &s.bottle, 30);
    let (st, t) = c
        .call(Method::POST, &url, &admin, Some(body.clone()))
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{t}");
    assert!(t["number"].as_str().unwrap_or_default().starts_with("D1-T"));
    assert!(
        t["number"]
            .as_str()
            .unwrap_or_default()
            .ends_with("-000001")
    );
    assert_eq!(dec(&t["total_value"]), Decimal::from(6000));
    assert_eq!(t["lines"][0]["quantity_base"].as_i64(), Some(30));
    let (st, again) = c.call(Method::POST, &url, &admin, Some(body)).await?;
    assert_eq!(
        (st, again["id"].clone()),
        (StatusCode::OK, t["id"].clone()),
        "rejeu idempotent"
    );

    let src = stock(&c, &admin, s.d1, s.product).await?;
    assert_eq!(src["quantity_base"].as_i64(), Some(18));
    assert_eq!(dec(&src["stock_value"]), Decimal::from(3600));
    let dst = stock(&c, &admin, s.d2, s.product).await?;
    assert_eq!(dst["quantity_base"].as_i64(), Some(30));
    assert_eq!(dec(&dst["stock_value"]), Decimal::from(6000));
    assert_eq!(dec(&dst["avg_cost"]), Decimal::from(200));
    assert_eq!(
        dst["balances"][0]["packaging_id"].as_str(),
        Some(s.bottle.as_str())
    );

    // Retour partiel D2 → D1 en bouteilles : valeur au CUMP de D2.
    let (st, back) = c
        .call(
            Method::POST,
            &format!("/depots/{}/transfers", s.d2),
            &admin,
            Some(transfer("trf-0000004", s.d1, &s.bottle, 6)),
        )
        .await?;
    assert_eq!(
        (st, dec(&back["total_value"])),
        (StatusCode::CREATED, Decimal::from(1200))
    );
    let total: Decimal = sqlx::query_scalar("SELECT sum(stock_value) FROM stock_items")
        .fetch_one(&c.db)
        .await?;
    assert_eq!(total, Decimal::from(9600), "valeur globale conservée");

    // Listes par direction.
    let list = |d: Uuid, q: &'static str| {
        let c = &c;
        let admin = &admin;
        async move {
            let (_, v) = c
                .call(
                    Method::GET,
                    &format!("/depots/{d}/transfers{q}"),
                    admin,
                    None,
                )
                .await?;
            R::<usize>::Ok(v["items"].as_array().map_or(0, Vec::len))
        }
    };
    assert_eq!(list(s.d2, "").await?, 2);
    assert_eq!(list(s.d2, "?direction=incoming").await?, 1);
    assert_eq!(list(s.d2, "?direction=outgoing").await?, 1);
    assert!(
        c.audit_actions()
            .await?
            .iter()
            .any(|a| a == "stock.transfer")
    );
    Ok(())
}

#[sqlx::test]
async fn transfer_rights_and_visibility(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (sup_id, sup) = c.user("chef", Role::Superuser).await?;
    let (staff_id, staff) = c.user("magasinier", Role::Staff).await?;
    let s = setup(&c, &admin).await?;
    for (id, depots) in [(sup_id, json!([s.d1])), (staff_id, json!([s.d2]))] {
        let (st, _) = c
            .call(
                Method::PATCH,
                &format!("/users/{id}"),
                &admin,
                Some(json!({"depot_ids": depots})),
            )
            .await?;
        assert_eq!(st, StatusCode::OK);
    }
    let url = format!("/depots/{}/transfers", s.d1);

    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &staff,
            Some(transfer("trf-0000010", s.d2, &s.crate_, 1)),
        )
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN, "Staff");
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &sup,
            Some(transfer("trf-0000011", s.d2, &s.crate_, 1)),
        )
        .await?;
    assert_eq!(
        st,
        StatusCode::FORBIDDEN,
        "Superuser sans accès à la destination"
    );

    // Casier entier : reçu en casier à destination.
    let (st, t) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(transfer("trf-0000012", s.d2, &s.crate_, 1)),
        )
        .await?;
    assert_eq!(
        (st, dec(&t["total_value"])),
        (StatusCode::CREATED, Decimal::from(4800))
    );
    let get = format!("/transfers/{}", id_of(&t)?);
    let (st, detail) = c.call(Method::GET, &get, &staff, None).await?;
    assert_eq!(st, StatusCode::OK, "visible depuis la destination");
    assert!(detail["user_name"].is_string());
    assert!(detail["lines"][0]["product_name"].is_string());
    assert!(detail["lines"][0]["packaging_name"].is_string());
    let (st, _) = c.call(Method::GET, &get, &sup, None).await?;
    assert_eq!(st, StatusCode::OK, "visible depuis la source");
    let (_, other) = c.user("autre", Role::Staff).await?;
    let (st, _) = c.call(Method::GET, &get, &other, None).await?;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (st, _) = c.call(Method::GET, &url, &staff, None).await?;
    assert_eq!(st, StatusCode::FORBIDDEN, "liste d'un dépôt non attribué");
    Ok(())
}
