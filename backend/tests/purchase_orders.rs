//! Commandes fournisseurs : création, reliquat, réceptions partielles (achats liés), solde, annulation.
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

struct Setup {
    depot: Uuid,
    product: Uuid,
    /// [bouteille, casier 24]
    pk: [String; 2],
    supplier: Uuid,
}

async fn setup(c: &Ctx, admin: &str) -> R<Setup> {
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
                "base_unit": {"name": "bouteille"},
                "packagings": [{"name": "casier", "units_per_package": 24}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{p}");
    let pk = |i: usize| {
        p["packagings"][i]["id"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    };
    let (_, s) = c
        .call(
            Method::POST,
            "/suppliers",
            admin,
            Some(json!({"code": "F1", "name": "Brasserie"})),
        )
        .await?;
    Ok(Setup {
        depot: id_of(&d)?,
        product: id_of(&p)?,
        pk: [pk(0), pk(1)],
        supplier: id_of(&s)?,
    })
}

/// Commande : 10 bouteilles à 400 + 5 casiers à 1000 = 9000.
fn order(key: &str, s: &Setup) -> Value {
    json!({
        "idempotency_key": key, "supplier_id": s.supplier, "expected_date": "2030-01-15",
        "lines": [
            {"packaging_id": s.pk[0], "quantity": 10, "unit_cost": "400"},
            {"packaging_id": s.pk[1], "quantity": 5, "unit_cost": "1000"}
        ]
    })
}

async fn stock_base(c: &Ctx, token: &str, s: &Setup) -> R<i64> {
    let (_, v) = c
        .call(
            Method::GET,
            &format!("/depots/{}/stock?product_id={}", s.depot, s.product),
            token,
            None,
        )
        .await?;
    Ok(v["items"][0]["quantity_base"].as_i64().unwrap_or(0))
}

async fn create_order(c: &Ctx, admin: &str, s: &Setup, key: &str) -> R<Value> {
    let (st, o) = c
        .call(
            Method::POST,
            &format!("/depots/{}/purchase-orders", s.depot),
            admin,
            Some(order(key, s)),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{o}");
    Ok(o)
}

#[sqlx::test]
async fn order_create_list_get(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, staff) = c.user("caissier", Role::Staff).await?;
    let (_, outsider) = c.user("chef", Role::Superuser).await?;
    let s = setup(&c, &admin).await?;
    let url = format!("/depots/{}/purchase-orders", s.depot);

    let (st, _) = c
        .call(Method::POST, &url, &staff, Some(order("cmd-000001", &s)))
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);

    let (st, o) = c
        .call(Method::POST, &url, &admin, Some(order("cmd-000002", &s)))
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{o}");
    assert!(
        o["number"]
            .as_str()
            .unwrap_or_default()
            .starts_with("D1-BC")
    );
    assert_eq!(
        (o["status"].as_str(), o["total"].as_str()),
        (Some("open"), Some("9000"))
    );
    assert_eq!(o["supplier_name"].as_str(), Some("Brasserie"));
    assert_eq!(o["expected_date"].as_str(), Some("2030-01-15"));
    assert_eq!(o["lines"][0]["remaining_quantity"].as_i64(), Some(10));
    assert_eq!(o["lines"][1]["units_per_package"].as_i64(), Some(24));
    assert_eq!(o["receipts"].as_array().map(Vec::len), Some(0));

    let (st, again) = c
        .call(Method::POST, &url, &admin, Some(order("cmd-000002", &s)))
        .await?;
    assert_eq!((st, again["id"].clone()), (StatusCode::OK, o["id"].clone()));

    let dup = json!({
        "idempotency_key": "cmd-000003", "supplier_id": s.supplier,
        "lines": [
            {"packaging_id": s.pk[0], "quantity": 1, "unit_cost": "400"},
            {"packaging_id": s.pk[0], "quantity": 2, "unit_cost": "400"}
        ]
    });
    let (st, _) = c.call(Method::POST, &url, &admin, Some(dup)).await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "conditionnement en double");

    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(json!({"idempotency_key": "cmd-000004", "supplier_id": s.supplier, "lines": []})),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "sans lignes");

    c.call(
        Method::PATCH,
        &format!("/suppliers/{}", s.supplier),
        &admin,
        Some(json!({"is_active": false})),
    )
    .await?;
    let (st, _) = c
        .call(Method::POST, &url, &admin, Some(order("cmd-000005", &s)))
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "fournisseur inactif");

    let (st, list) = c
        .call(
            Method::GET,
            &format!("{url}?status=pending&q=bc"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{list}");
    assert_eq!(list["items"].as_array().map(Vec::len), Some(1));
    assert_eq!(list["items"][0]["remaining_lines"].as_i64(), Some(2));
    let (_, list) = c
        .call(Method::GET, &format!("{url}?status=received"), &admin, None)
        .await?;
    assert_eq!(list["items"].as_array().map(Vec::len), Some(0));

    let detail = format!("/purchase-orders/{}", id_of(&o)?);
    let (st, _) = c.call(Method::GET, &detail, &outsider, None).await?;
    assert_eq!(st, StatusCode::NOT_FOUND, "autre dépôt");
    let (st, _) = c.call(Method::GET, &detail, &staff, None).await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, got) = c.call(Method::GET, &detail, &admin, None).await?;
    assert_eq!(
        (st, got["number"].clone()),
        (StatusCode::OK, o["number"].clone())
    );

    assert_eq!(stock_base(&c, &admin, &s).await?, 0, "aucun effet stock");
    Ok(())
}
