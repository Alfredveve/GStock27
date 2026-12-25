//! Fournisseurs et achats : fiche, réception au coût réel (CUMP), dette, paiements, caisse.
mod common;

use std::str::FromStr;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

/// Dépôt + soda (bouteille, 100 en stock à 400) + fournisseur. Renvoie (dépôt, produit, cdt, fournisseur).
async fn setup(c: &Ctx, admin: &str) -> R<(Uuid, Uuid, String, Uuid)> {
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
            "sku": "SOD", "name": "Soda", "base_unit": {"name": "bouteille", "price_retail": "650"}
        })))
        .await?;
    let product = id_of(&p)?;
    let pk = p["packagings"][0]["id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    c.call(
        Method::POST,
        &format!("/depots/{depot}/stock/adjustments"),
        admin,
        Some(json!({
            "idempotency_key": "stock-init-01", "reason": "init",
            "lines": [{"packaging_id": pk, "quantity": 100, "unit_cost": "400"}]
        })),
    )
    .await?;
    let (_, s) = c
        .call(
            Method::POST,
            "/suppliers",
            admin,
            Some(json!({"code": "F1", "name": "Brasserie"})),
        )
        .await?;
    Ok((depot, product, pk, id_of(&s)?))
}

fn purchase(key: &str, supplier: Uuid, pk: &str, qty: i64, cost: &str, payments: Value) -> Value {
    json!({"idempotency_key": key, "supplier_id": supplier, "supplier_reference": "FAC-9",
           "lines": [{"packaging_id": pk, "quantity": qty, "unit_cost": cost}],
           "payments": payments})
}

fn pay(key: &str, depot: Uuid, amount: &str, method: &str) -> Value {
    json!({"idempotency_key": key, "depot_id": depot, "amount": amount, "method": method})
}

fn dec(v: &Value) -> Decimal {
    v.as_str()
        .and_then(|s| Decimal::from_str(s).ok())
        .unwrap_or(Decimal::MIN)
}

#[sqlx::test]
async fn supplier_crud_and_rights(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, staff) = c.user("caissier", Role::Staff).await?;

    let body = json!({"code": "F1", "name": "Brasserie", "phone": " 0700 "});
    let (st, _) = c
        .call(Method::POST, "/suppliers", &staff, Some(body.clone()))
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, s) = c
        .call(Method::POST, "/suppliers", &admin, Some(body))
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{s}");
    assert_eq!(
        (s["balance"].as_str(), s["phone"].as_str()),
        (Some("0"), Some("0700"))
    );
    let id = id_of(&s)?;
    let (st, _) = c
        .call(
            Method::POST,
            "/suppliers",
            &admin,
            Some(json!({"code": "f1", "name": "Doublon"})),
        )
        .await?;
    assert_eq!(
        st,
        StatusCode::CONFLICT,
        "code unique insensible à la casse"
    );

    let url = format!("/suppliers/{id}");
    let (st, _) = c
        .call(Method::PATCH, &url, &staff, Some(json!({"name": "X"})))
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, v) = c
        .call(
            Method::PATCH,
            &url,
            &admin,
            Some(json!({"phone": "", "is_active": false})),
        )
        .await?;
    assert_eq!(
        (st, v["phone"].clone(), v["is_active"].as_bool()),
        (StatusCode::OK, Value::Null, Some(false))
    );
    // Lecture ouverte au Staff ; recherche par nom/code.
    let (st, list) = c
        .call(Method::GET, "/suppliers?search=brass", &staff, None)
        .await?;
    assert_eq!(
        (st, list["items"].as_array().map(Vec::len)),
        (StatusCode::OK, Some(1))
    );
    Ok(())
}

#[sqlx::test]
async fn purchase_receipt_debt_and_payments(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, staff) = c.user("caissier", Role::Staff).await?;
    let (depot, product, pk, supplier) = setup(&c, &admin).await?;
    let url = format!("/depots/{depot}/purchases");

    // Droits et validations.
    let body = purchase("achat-000001", supplier, &pk, 50, "460", json!([]));
    let (st, _) = c.call(Method::POST, &url, &staff, Some(body)).await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let over = purchase(
        "achat-000002",
        supplier,
        &pk,
        50,
        "460",
        json!([{"method": "bank_transfer", "amount": "23001"}]),
    );
    let (st, _) = c.call(Method::POST, &url, &admin, Some(over)).await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "trop-perçu");
    let credit = purchase(
        "achat-000003",
        supplier,
        &pk,
        50,
        "460",
        json!([{"method": "credit", "amount": "100"}]),
    );
    let (st, _) = c.call(Method::POST, &url, &admin, Some(credit)).await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);

    // Espèces sans session de caisse → 400.
    let mixed = json!([{"method": "cash", "amount": "5000"},
                       {"method": "bank_transfer", "amount": "3000", "reference": "VIR-1"}]);
    let body = purchase("achat-000004", supplier, &pk, 50, "460", mixed.clone());
    let (st, e) = c.call(Method::POST, &url, &admin, Some(body)).await?;
    assert_eq!(
        (st, e["error"]["code"].as_str()),
        (StatusCode::BAD_REQUEST, Some("CASH_SESSION_REQUIRED"))
    );
    c.fund_safe(depot, "1000000").await?;
    let (_, session) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/cash-sessions"),
            &admin,
            Some(json!({"opening_float": "10000"})),
        )
        .await?;
    let session = id_of(&session)?;

    // 50 bouteilles à 460 = 23000 ; 8000 payés → dette 15000.
    let body = purchase("achat-000005", supplier, &pk, 50, "460", mixed);
    let (st, p) = c
        .call(Method::POST, &url, &admin, Some(body.clone()))
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{p}");
    assert!(p["number"].as_str().unwrap_or_default().starts_with("D1-A"));
    assert!(
        p["number"]
            .as_str()
            .unwrap_or_default()
            .ends_with("-000001")
    );
    assert_eq!(
        (p["total"].as_str(), p["paid_total"].as_str()),
        (Some("23000"), Some("8000"))
    );
    assert_eq!(p["lines"][0]["quantity_base"].as_i64(), Some(50));
    assert_eq!(p["ledger"].as_array().map(Vec::len), Some(3));
    let (st, again) = c.call(Method::POST, &url, &admin, Some(body)).await?;
    assert_eq!(
        (st, again["number"].clone()),
        (StatusCode::OK, p["number"].clone()),
        "rejeu idempotent"
    );

    // Stock : 150 bouteilles, valeur 40000 + 23000, CUMP 420.
    let (_, stock) = c
        .call(
            Method::GET,
            &format!("/depots/{depot}/stock?product_id={product}"),
            &admin,
            None,
        )
        .await?;
    let item = &stock["items"][0];
    assert_eq!(item["quantity_base"].as_i64(), Some(150));
    assert_eq!(dec(&item["stock_value"]), Decimal::from(63000));
    assert_eq!(dec(&item["avg_cost"]), Decimal::from(420));

    let (_, s) = c
        .call(Method::GET, &format!("/suppliers/{supplier}"), &staff, None)
        .await?;
    assert_eq!(s["balance"].as_str(), Some("15000"));
    let (_, cs) = c
        .call(
            Method::GET,
            &format!("/cash-sessions/{session}"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(cs["current_cash"].as_str(), Some("5000"));

    // Règlements ultérieurs.
    let pay_url = format!("/suppliers/{supplier}/payments");
    let (st, _) = c
        .call(
            Method::POST,
            &pay_url,
            &admin,
            Some(pay("regl-0000001", depot, "15001", "bank_transfer")),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "règlement > solde dû");
    let (st, _) = c
        .call(
            Method::POST,
            &pay_url,
            &admin,
            Some(pay("regl-0000002", depot, "6000", "cash")),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "espèces insuffisantes");
    let (st, _) = c
        .call(
            Method::POST,
            &pay_url,
            &staff,
            Some(pay("regl-0000003", depot, "10", "cash")),
        )
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, v) = c
        .call(
            Method::POST,
            &pay_url,
            &admin,
            Some(pay("regl-0000004", depot, "5000", "cash")),
        )
        .await?;
    assert_eq!(
        (st, v["balance"].as_str()),
        (StatusCode::CREATED, Some("10000"))
    );
    let (st, v) = c
        .call(
            Method::POST,
            &pay_url,
            &admin,
            Some(pay("regl-0000004", depot, "5000", "cash")),
        )
        .await?;
    assert_eq!(
        (st, v["balance"].as_str()),
        (StatusCode::OK, Some("10000")),
        "rejeu sans double écriture"
    );
    let (_, cs) = c
        .call(
            Method::GET,
            &format!("/cash-sessions/{session}"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(cs["current_cash"].as_str(), Some("0"));

    let (_, l) = c
        .call(
            Method::GET,
            &format!("/suppliers/{supplier}/ledger"),
            &admin,
            None,
        )
        .await?;
    let amounts: Vec<&str> = l["items"]
        .as_array()
        .map(|a| a.iter().filter_map(|e| e["amount"].as_str()).collect())
        .unwrap_or_default();
    assert_eq!(amounts, ["-5000", "-3000", "-5000", "23000"]);
    // Noms joints : opérateur partout, numéro d'achat sur l'écriture d'achat seulement.
    let items = l["items"].as_array().cloned().unwrap_or_default();
    assert!(items.iter().all(|e| e["user_name"].is_string()));
    assert!(
        items[3]["purchase_number"]
            .as_str()
            .is_some_and(|n| n.contains("-A"))
    );
    assert!(items[0]["purchase_number"].is_null());

    // Lecture : liste du dépôt, détail ; fournisseur inactif refusé.
    let (_, list) = c.call(Method::GET, &url, &admin, None).await?;
    assert_eq!(list["items"].as_array().map(Vec::len), Some(1), "{list}");
    assert!(list["items"][0]["supplier_name"].is_string());
    assert!(list["items"][0]["user_name"].is_string());
    let number = list["items"][0]["number"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let (_, found) = c
        .call(
            Method::GET,
            &format!("{url}?q={}", &number[number.len() - 4..]),
            &admin,
            None,
        )
        .await?;
    assert_eq!(found["items"].as_array().map(Vec::len), Some(1));
    let (_, none) = c
        .call(Method::GET, &format!("{url}?q=zzz"), &admin, None)
        .await?;
    assert_eq!(none["items"].as_array().map(Vec::len), Some(0));
    let (st, detail) = c
        .call(
            Method::GET,
            &format!("/purchases/{}", id_of(&p)?),
            &admin,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::OK);
    assert!(detail["supplier_name"].is_string());
    assert!(
        detail["lines"][0]["product_name"].is_string()
            && detail["lines"][0]["packaging_name"].is_string()
    );
    assert!(detail["ledger"][0]["purchase_number"].is_string());
    c.call(
        Method::PATCH,
        &format!("/suppliers/{supplier}"),
        &admin,
        Some(json!({"is_active": false})),
    )
    .await?;
    let body = purchase("achat-000006", supplier, &pk, 1, "460", json!([]));
    let (st, _) = c.call(Method::POST, &url, &admin, Some(body)).await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "fournisseur inactif");

    let actions = c.audit_actions().await?;
    assert!(actions.iter().any(|a| a == "purchase.create"));
    assert_eq!(
        actions.iter().filter(|a| *a == "supplier.payment").count(),
        1
    );
    Ok(())
}
