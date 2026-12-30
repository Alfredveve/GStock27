//! Consignes : catalogue d'emballages, composition des conditionnements, vides du dépôt,
//! soldes clients / fournisseurs, opérations idempotentes.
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

/// Quantité d'un emballage (par code) dans une réponse de soldes.
fn qty(b: &Value, code: &str) -> i64 {
    b["items"]
        .as_array()
        .and_then(|a| a.iter().find(|i| i["code"] == code))
        .and_then(|i| i["quantity"].as_i64())
        .unwrap_or(0)
}

fn pk_of(p: &Value, name: &str) -> String {
    p["packagings"]
        .as_array()
        .and_then(|a| a.iter().find(|x| x["name"] == name))
        .and_then(|x| x["id"].as_str())
        .unwrap_or_default()
        .to_string()
}

fn op(key: &str, kind: &str, party: Value, lines: Value) -> Value {
    let mut v = json!({"idempotency_key": key, "movement_type": kind, "lines": lines});
    if let (Some(o), Some(p)) = (v.as_object_mut(), party.as_object()) {
        o.extend(p.clone());
    }
    v
}

async fn get(c: &Ctx, token: &str, url: &str) -> R<Value> {
    Ok(c.call(Method::GET, url, token, None).await?.1)
}

#[sqlx::test]
async fn containers_composition_and_balances(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (staff_id, staff) = c.user("caissier", Role::Staff).await?;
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

    // Hiérarchie d'unités : casier = 24 bouteilles, pack = 6 canettes, carton = 12 litres.
    let mut products = Vec::new();
    for (sku, base, pk, n) in [
        ("BRA", "bouteille", "casier", 24),
        ("JUS", "canette", "pack", 6),
        ("EAU", "litre", "carton", 12),
    ] {
        let (st, p) = c
            .call(
                Method::POST,
                "/products",
                &admin,
                Some(json!({
                    "sku": sku, "name": sku, "base_unit": {"name": base},
                    "packagings": [{"name": pk, "units_per_package": n}]
                })),
            )
            .await?;
        assert_eq!(st, StatusCode::CREATED, "{p}");
        products.push(p);
    }
    let (beer, juice) = (&products[0], &products[1]);
    let (bottle, crate_, pack) = (
        pk_of(beer, "bouteille"),
        pk_of(beer, "casier"),
        pk_of(juice, "pack"),
    );
    let beer_id = id_of(beer)?;

    // Catalogue d'emballages.
    let body = json!({"code": "CAS", "name": "Casier 24", "deposit_price": "1500"});
    let (st, _) = c
        .call(Method::POST, "/containers", &staff, Some(body.clone()))
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, cas) = c
        .call(Method::POST, "/containers", &admin, Some(body))
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{cas}");
    let (_, btl) = c
        .call(
            Method::POST,
            "/containers",
            &admin,
            Some(json!({"code": "BTL", "name": "Bouteille 65cl", "deposit_price": "100"})),
        )
        .await?;
    let (st, _) = c
        .call(
            Method::POST,
            "/containers",
            &admin,
            Some(json!({"code": "cas", "name": "x"})),
        )
        .await?;
    assert_eq!(st, StatusCode::CONFLICT);
    let (cas_id, btl_id) = (id_of(&cas)?, id_of(&btl)?);

    // Composition : casier → 1 casier + 24 bouteilles ; bouteille → 1 bouteille.
    let comp = |pk: &str| format!("/products/{beer_id}/packagings/{pk}/containers");
    let items = json!({"items": [{"container_id": cas_id, "quantity": 1},
                                 {"container_id": btl_id, "quantity": 24}]});
    let (st, _) = c
        .call(Method::PUT, &comp(&crate_), &staff, Some(items.clone()))
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, _) = c
        .call(
            Method::PUT,
            &comp(&crate_),
            &admin,
            Some(json!({"items": [
                {"container_id": cas_id, "quantity": 1}, {"container_id": cas_id, "quantity": 2}
            ]})),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "doublon");
    let (st, v) = c
        .call(Method::PUT, &comp(&crate_), &admin, Some(items))
        .await?;
    assert_eq!((st, v.as_array().map(Vec::len)), (StatusCode::OK, Some(2)));
    c.call(
        Method::PUT,
        &comp(&bottle),
        &admin,
        Some(json!({"items": [{"container_id": btl_id, "quantity": 1}]})),
    )
    .await?;
    let (_, v) = c.call(Method::GET, &comp(&crate_), &staff, None).await?;
    assert_eq!(v.as_array().map(Vec::len), Some(2));
    let (st, _) = c
        .call(
            Method::GET,
            &format!("/products/{beer_id}/packagings/{pack}/containers"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(
        st,
        StatusCode::NOT_FOUND,
        "conditionnement d'un autre produit"
    );

    let (_, cu) = c
        .call(
            Method::POST,
            "/customers",
            &admin,
            Some(json!({"phone": "0600000000", "code": "C1", "name": "Bar"})),
        )
        .await?;
    let customer = id_of(&cu)?;
    let (_, su) = c
        .call(
            Method::POST,
            "/suppliers",
            &admin,
            Some(json!({"code": "F1", "name": "Brasserie"})),
        )
        .await?;
    let supplier = id_of(&su)?;
    let url = format!("/depots/{depot}/containers/movements");
    let cust = json!({"customer_id": customer});
    let supp = json!({"supplier_id": supplier});
    let customer_bal = format!("/customers/{customer}/containers");
    let depot_bal = format!("/depots/{depot}/containers");

    // Client : 2 casiers pleins partis → 2 casiers + 48 bouteilles à rendre (7800 de consigne).
    let out = op(
        "emb-00000001",
        "customer_out",
        cust.clone(),
        json!([{"packaging_id": crate_, "quantity": 2}]),
    );
    let (st, r) = c
        .call(Method::POST, &url, &staff, Some(out.clone()))
        .await?;
    assert_eq!(st, StatusCode::OK, "{r}");
    let (_, again) = c.call(Method::POST, &url, &staff, Some(out)).await?;
    assert_eq!(again["operation_id"], r["operation_id"], "rejeu idempotent");
    let b = get(&c, &admin, &customer_bal).await?;
    assert_eq!((qty(&b, "CAS"), qty(&b, "BTL")), (2, 48));
    assert_eq!(dec(&b["total_deposit_value"]), Decimal::from(7800));

    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &staff,
            Some(op(
                "emb-00000002",
                "customer_out",
                cust.clone(),
                json!([{"packaging_id": pack, "quantity": 1}]),
            )),
        )
        .await?;
    assert_eq!(
        st,
        StatusCode::BAD_REQUEST,
        "pack de canettes : emballage perdu"
    );
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &staff,
            Some(op(
                "emb-00000003",
                "customer_out",
                json!({}),
                json!([{"container_id": cas_id, "quantity": 1}]),
            )),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "client requis");

    // Retour : 1 casier complet + 4 bouteilles en vrac.
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &staff,
            Some(op(
                "emb-00000004",
                "customer_return",
                cust.clone(),
                json!([{"packaging_id": crate_, "quantity": 3}]),
            )),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "plus que détenu");
    let (st, _) = c
        .call(Method::POST, &url, &staff, Some(op("emb-00000005", "customer_return", cust.clone(),
              json!([{"packaging_id": crate_, "quantity": 1}, {"packaging_id": bottle, "quantity": 4}]))))
        .await?;
    assert_eq!(st, StatusCode::OK);
    let b = get(&c, &admin, &customer_bal).await?;
    assert_eq!((qty(&b, "CAS"), qty(&b, "BTL")), (1, 20));
    let e = get(&c, &admin, &depot_bal).await?;
    assert_eq!((qty(&e, "CAS"), qty(&e, "BTL")), (1, 28));

    // Fournisseur : réception d'un casier plein puis retour de vides.
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &staff,
            Some(op(
                "emb-00000006",
                "supplier_in",
                supp.clone(),
                json!([{"packaging_id": crate_, "quantity": 1}]),
            )),
        )
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN, "Staff");
    c.call(
        Method::POST,
        &url,
        &admin,
        Some(op(
            "emb-00000007",
            "supplier_in",
            supp.clone(),
            json!([{"packaging_id": crate_, "quantity": 2}]),
        )),
    )
    .await?;
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(op(
                "emb-00000008",
                "supplier_return",
                supp.clone(),
                json!([{"container_id": cas_id, "quantity": 2}]),
            )),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "vides insuffisants au dépôt");
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(op(
                "emb-00000009",
                "supplier_return",
                supp.clone(),
                json!([{"packaging_id": crate_, "quantity": 1}]),
            )),
        )
        .await?;
    assert_eq!(st, StatusCode::OK);
    let (_, s) = c
        .call(
            Method::GET,
            &format!("/suppliers/{supplier}/containers"),
            &staff,
            None,
        )
        .await?;
    assert_eq!((qty(&s, "CAS"), qty(&s, "BTL")), (1, 24));
    let e = get(&c, &admin, &depot_bal).await?;
    assert_eq!((qty(&e, "CAS"), qty(&e, "BTL")), (0, 4));

    // Ajustement (casse) : motif obligatoire, audité, signé.
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(op(
                "emb-00000010",
                "adjustment",
                json!({}),
                json!([{"container_id": btl_id, "quantity": -2}]),
            )),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "motif requis");
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(op(
                "emb-00000011",
                "adjustment",
                json!({"reason": "casse"}),
                json!([{"container_id": btl_id, "quantity": -2}]),
            )),
        )
        .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(qty(&get(&c, &admin, &depot_bal).await?, "BTL"), 2);
    assert!(
        c.audit_actions()
            .await?
            .iter()
            .any(|a| a == "container.adjust")
    );

    let (_, m) = c.call(Method::GET, &url, &staff, None).await?;
    assert_eq!(m["items"].as_array().map(Vec::len), Some(9));
    let (_, other) = c.user("autre", Role::Staff).await?;
    let (st, _) = c.call(Method::GET, &url, &other, None).await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    Ok(())
}
