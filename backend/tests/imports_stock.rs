//! Reprise des données : stock initial valorisé (mouvements `opening`).
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const CSV: &str = "text/csv";

struct Fx {
    admin: String,
    depot: Uuid,
    beer: Uuid,
    bottle: Uuid,
}

async fn setup(c: &Ctx) -> R<Fx> {
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (st, d) = c
        .call(
            Method::POST,
            "/depots",
            &admin,
            Some(json!({"code": "D1", "name": "Central"})),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{d}");
    let (st, p) = c
        .call(
            Method::POST,
            "/products",
            &admin,
            Some(json!({
                "sku": "BIERE", "name": "Bière",
                "base_unit": {"name": "bouteille", "price_retail": "650"},
                "packagings": [{"name": "casier", "units_per_package": 24}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{p}");
    let (st, s) = c
        .call(
            Method::POST,
            "/products",
            &admin,
            Some(json!({
                "sku": "LIVR", "name": "Livraison", "kind": "service",
                "base_unit": {"name": "course", "price_retail": "1000"}
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{s}");
    let bottle = p["packagings"]
        .as_array()
        .and_then(|a| a.iter().find(|x| x["name"] == "bouteille"))
        .map(id_of)
        .ok_or("bouteille")??;
    Ok(Fx {
        admin,
        depot: id_of(&d)?,
        beer: id_of(&p)?,
        bottle,
    })
}

fn file(lines: &[&str]) -> Vec<u8> {
    let mut s = String::from("SKU;Conditionnement;Quantité;Coût unitaire\n");
    for l in lines {
        s.push_str(l);
        s.push('\n');
    }
    s.into_bytes()
}

async fn apply(c: &Ctx, f: &Fx, key: &str, body: Vec<u8>) -> R<(StatusCode, Value)> {
    c.upload(
        &format!(
            "/imports/stock?mode=apply&depot_id={}&idempotency_key={key}",
            f.depot
        ),
        &f.admin,
        CSV,
        body,
    )
    .await
}

#[sqlx::test]
async fn opening_stock_valued(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let f = setup(&c).await?;
    let body = file(&["BIERE;casier;10;18000", "biere;BOUTEILLE;5;800"]);
    let (st, v) = c
        .upload(
            &format!("/imports/stock?mode=check&depot_id={}", f.depot),
            &f.admin,
            CSV,
            body.clone(),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["summary"]["stock_value"], "184000", "{v}");
    let (st, v) = apply(&c, &f, "import-st1", body).await?;
    assert_eq!(st, StatusCode::OK, "{v}");

    let (st, s) = c
        .call(
            Method::GET,
            &format!("/depots/{}/stock?product_id={}", f.depot, f.beer),
            &f.admin,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{s}");
    let item = &s["items"][0];
    assert_eq!(item["quantity_base"], 245, "{s}");
    assert_eq!(item["stock_value"], "184000");
    let kinds: Vec<(String, String)> = sqlx::query_as(
        "SELECT movement_type, reference_type FROM stock_movements WHERE product_id = $1",
    )
    .bind(f.beer)
    .fetch_all(&c.db)
    .await?;
    assert_eq!(kinds.len(), 2);
    assert!(kinds.iter().all(|(m, r)| m == "opening" && r == "import"));
    assert!(
        c.audit_actions()
            .await?
            .contains(&"import.stock".to_string())
    );
    Ok(())
}

#[sqlx::test]
async fn apply_twice_rejected(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let f = setup(&c).await?;
    let (st, _) = apply(&c, &f, "import-st1", file(&["BIERE;casier;1;18000"])).await?;
    assert_eq!(st, StatusCode::OK);
    let (st, v) = apply(&c, &f, "import-st2", file(&["BIERE;casier;1;18000"])).await?;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert_eq!(v["errors"][0]["code"], "OPENING_ALREADY_SET");
    Ok(())
}

#[sqlx::test]
async fn service_and_unknown_refused(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let f = setup(&c).await?;
    let (st, v) = apply(
        &c,
        &f,
        "import-st1",
        file(&[
            "LIVR;course;1;10",
            "BIERE;pack;1;10",
            "BIERE;casier;0;10",
            "BIERE;casier;1;10",
            "BIERE;Casier;2;10",
        ]),
    )
    .await?;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    let codes: Vec<(u64, &str)> = v["errors"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|e| {
                    (
                        e["line"].as_u64().unwrap_or(0),
                        e["code"].as_str().unwrap_or(""),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(
        codes,
        vec![
            (2, "NOT_STOCKED"),
            (3, "UNKNOWN_PACKAGING"),
            (4, "INVALID_VALUE"),
            (6, "DUPLICATE_LINE"),
        ]
    );
    Ok(())
}

#[sqlx::test]
async fn product_with_activity_refused(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let f = setup(&c).await?;
    let (st, v) = c
        .call(
            Method::POST,
            &format!("/depots/{}/stock/adjustments", f.depot),
            &f.admin,
            Some(json!({
                "idempotency_key": "entree-0001", "reason": "test",
                "lines": [{"packaging_id": f.bottle, "quantity": 3, "unit_cost": "700"}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    let (st, v) = apply(&c, &f, "import-st1", file(&["BIERE;casier;1;18000"])).await?;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert_eq!(v["errors"][0]["code"], "OPENING_ALREADY_SET");
    assert_eq!(v["errors"][0]["line"], 2);
    Ok(())
}
