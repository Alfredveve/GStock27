//! Instantané du dépôt pour la caisse hors ligne (`GET /depots/{depot_id}/sync/snapshot`) :
//! contenu sans coûts ni soldes, ETag / 304, droits.
mod common;

use axum::http::{Method, StatusCode, header};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

/// Dépôt D1, bière (bouteille 650, casier 24), 2 casiers en stock, un client actif, un inactif.
async fn shop(c: &Ctx, admin: &str) -> R<(Uuid, String)> {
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
    let pk = |i: usize| {
        p["packagings"][i]["id"]
            .as_str()
            .unwrap_or_default()
            .to_string()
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
    for (code, active) in [("C1", true), ("C2", false)] {
        let (st, cu) = c
            .call(
                Method::POST,
                "/customers",
                admin,
                Some(json!({"code": code, "name": format!("Client {code}"), "phone": "620000000"})),
            )
            .await?;
        assert_eq!(st, StatusCode::CREATED, "{cu}");
        if !active {
            let (st, v) = c
                .call(
                    Method::PATCH,
                    &format!("/customers/{}", id_of(&cu)?),
                    admin,
                    Some(json!({"is_active": false})),
                )
                .await?;
            assert_eq!(st, StatusCode::OK, "{v}");
        }
    }
    Ok((depot, pk(0)))
}

fn has_key(v: &Value, key: &str) -> bool {
    match v {
        Value::Object(m) => m.iter().any(|(k, v)| k == key || has_key(v, key)),
        Value::Array(a) => a.iter().any(|v| has_key(v, key)),
        _ => false,
    }
}

#[sqlx::test]
async fn snapshot_lists_catalog_stock_customers(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (depot, bouteille) = shop(&c, &admin).await?;
    let (st, v) = c
        .call(
            Method::GET,
            &format!("/depots/{depot}/sync/snapshot"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["depot"]["code"], "D1");
    let pks = &v["products"][0]["packagings"];
    let b = pks
        .as_array()
        .and_then(|a| a.iter().find(|p| p["id"] == bouteille.as_str()))
        .ok_or("bouteille")?;
    assert_eq!(b["price_retail"], "650");
    assert_eq!(v["stock"][0]["quantity_base"], 48, "{v}");
    let customers = v["customers"].as_array().ok_or("customers")?;
    assert_eq!(customers.len(), 1, "clients actifs seulement : {v}");
    assert_eq!(customers[0]["code"], "C1");
    for k in [
        "avg_cost",
        "stock_value",
        "credit_limit",
        "balance",
        "last_avg_cost",
    ] {
        assert!(!has_key(&v, k), "clé interdite {k} : {v}");
    }
    Ok(())
}

#[sqlx::test]
async fn snapshot_304_when_unchanged(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (depot, bouteille) = shop(&c, &admin).await?;
    let uri = format!("/depots/{depot}/sync/snapshot");
    let (st, h, _) = c.raw(&uri, &admin).await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(
        h.get(header::CACHE_CONTROL).and_then(|v| v.to_str().ok()),
        Some("no-store")
    );
    let etag = h
        .get(header::ETAG)
        .and_then(|v| v.to_str().ok())
        .ok_or("etag")?
        .to_string();
    let (st, _, body) = c.raw_with(&uri, &admin, ("if-none-match", &etag)).await?;
    assert_eq!(st, StatusCode::NOT_MODIFIED);
    assert!(body.is_empty());

    let (st, cs) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/cash-sessions"),
            &admin,
            Some(json!({"opening_float": "0"})),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{cs}");
    let (st, s) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/sales"),
            &admin,
            Some(json!({"customer_id": common::WALK_IN,
                "idempotency_key": "vente-snap-01",
                "lines": [{"packaging_id": bouteille, "quantity": 1}],
                "payments": [{"method": "cash", "amount": "650"}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{s}");
    let (st, h, _) = c.raw_with(&uri, &admin, ("if-none-match", &etag)).await?;
    assert_eq!(st, StatusCode::OK);
    assert_ne!(
        h.get(header::ETAG).and_then(|v| v.to_str().ok()),
        Some(etag.as_str())
    );
    Ok(())
}

#[sqlx::test]
async fn snapshot_requires_depot_access(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, staff) = c.user("vendeur", Role::Staff).await?;
    let (depot, _) = shop(&c, &admin).await?;
    let (st, _) = c
        .call(
            Method::GET,
            &format!("/depots/{depot}/sync/snapshot"),
            &staff,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    Ok(())
}

#[sqlx::test]
async fn snapshot_includes_currency(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (depot, _) = shop(&c, &admin).await?;
    let uri = format!("/depots/{depot}/sync/snapshot");
    let (_, h1, body) = c.raw(&uri, &admin).await?;
    let v: Value = serde_json::from_slice(&body)?;
    assert_eq!(v["currency"]["code"], "XOF");
    let (s, _) = c
        .call(
            Method::PUT,
            "/settings/currency",
            &admin,
            Some(json!({"code": "GNF", "label": "GNF", "decimals": 0, "denominations": ["20000", "1"]})),
        )
        .await?;
    assert_eq!(s, StatusCode::OK);
    let (_, h2, body) = c.raw(&uri, &admin).await?;
    let v: Value = serde_json::from_slice(&body)?;
    assert_eq!(v["currency"]["code"], "GNF");
    assert_eq!(v["currency"]["label"], "GNF");
    assert_ne!(h1.get(header::ETAG), h2.get(header::ETAG));
    Ok(())
}
