//! Clients et vente à crédit : fiche, plafond d'encours, grand livre, règlements, annulation.
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

/// Dépôt + soda (bouteille 650, 100 en stock à 400). Renvoie (dépôt, conditionnement).
async fn setup(c: &Ctx, admin: &str) -> R<(Uuid, String)> {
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
    Ok((depot, pk))
}

async fn sell(c: &Ctx, token: &str, depot: Uuid, body: Value) -> R<(StatusCode, Value)> {
    c.call(
        Method::POST,
        &format!("/depots/{depot}/sales"),
        token,
        Some(body),
    )
    .await
}

fn credit_sale(key: &str, customer: Uuid, pk: &str, qty: i64, payments: Value) -> Value {
    json!({"idempotency_key": key, "customer_id": customer,
           "lines": [{"packaging_id": pk, "quantity": qty}], "payments": payments})
}

async fn balance(c: &Ctx, token: &str, id: Uuid) -> R<String> {
    let (_, v) = c
        .call(Method::GET, &format!("/customers/{id}"), token, None)
        .await?;
    Ok(v["balance"].as_str().unwrap_or_default().to_string())
}

#[sqlx::test]
async fn customer_crud_and_rights(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, staff) = c.user("caissier", Role::Staff).await?;

    // Staff : crée un client sans crédit ; plafond réservé Admin/Superuser.
    let (st, _) = c
        .call(
            Method::POST,
            "/customers",
            &staff,
            Some(json!({"phone": "0600000000", "code": "C1", "name": "Bar X", "credit_limit": "1000"})),
        )
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, cu) = c
        .call(
            Method::POST,
            "/customers",
            &staff,
            Some(json!({"code": "C1", "name": "Bar X", "phone": " 0700 "})),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{cu}");
    assert_eq!(
        (
            cu["credit_limit"].as_str(),
            cu["balance"].as_str(),
            cu["phone"].as_str()
        ),
        (Some("0"), Some("0"), Some("0700"))
    );
    let id = id_of(&cu)?;
    let (st, _) = c
        .call(
            Method::POST,
            "/customers",
            &staff,
            Some(json!({"phone": "0600000000", "code": "c1", "name": "Doublon"})),
        )
        .await?;
    assert_eq!(
        st,
        StatusCode::CONFLICT,
        "code unique insensible à la casse"
    );

    // PATCH : contact libre, plafond/activation Admin, montants en chaîne.
    let url = format!("/customers/{id}");
    let (st, _) = c
        .call(
            Method::PATCH,
            &url,
            &staff,
            Some(json!({"credit_limit": "5000"})),
        )
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, v) = c
        .call(Method::PATCH, &url, &staff, Some(json!({"phone": ""})))
        .await?;
    assert_eq!((st, v["phone"].clone()), (StatusCode::OK, Value::Null));
    let (st, _) = c
        .call(
            Method::PATCH,
            &url,
            &admin,
            Some(json!({"credit_limit": 5000})),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    let (_, v) = c
        .call(
            Method::PATCH,
            &url,
            &admin,
            Some(json!({"credit_limit": "5000"})),
        )
        .await?;
    assert_eq!(v["credit_limit"].as_str(), Some("5000"));

    // Recherche nom/code (jokers échappés) et téléphone exact.
    c.call(
        Method::POST,
        "/customers",
        &staff,
        Some(json!({"code": "C2", "name": "Maquis 100%", "phone": "0711"})),
    )
    .await?;
    for (q, n) in [
        ("bar", 1),
        ("100%25", 1),
        ("%25", 1),
        ("0711", 1),
        ("c", 2),
        ("zzz", 0),
    ] {
        let (_, l) = c
            .call(Method::GET, &format!("/customers?search={q}"), &staff, None)
            .await?;
        assert_eq!(l["items"].as_array().map(Vec::len), Some(n), "search={q}");
    }
    assert_eq!(c.audit_actions().await?, ["customer.credit"]);
    Ok(())
}

#[sqlx::test]
async fn credit_sale_payment_and_cancel(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (depot, pk) = setup(&c, &admin).await?;
    let (seller_id, seller) = c.user("caissier", Role::Staff).await?;
    c.call(
        Method::PATCH,
        &format!("/users/{seller_id}"),
        &admin,
        Some(json!({"depot_ids": [depot]})),
    )
    .await?;
    let (_, cu) = c
        .call(
            Method::POST,
            "/customers",
            &admin,
            Some(json!({"phone": "0600000000", "code": "C1", "name": "Bar X", "credit_limit": "2000"})),
        )
        .await?;
    let cid = id_of(&cu)?;

    // Crédit sans client → 400 ; plafond 2000 : 4 bouteilles (2600) à crédit → refusé.
    let (st, _) = sell(&c, &seller, depot, json!({"customer_id": common::WALK_IN, "idempotency_key": "vente-cr-0000",
        "lines": [{"packaging_id": pk, "quantity": 1}], "payments": [{"method": "credit", "amount": "650"}]})).await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    let (st, e) = sell(
        &c,
        &seller,
        depot,
        credit_sale(
            "vente-cr-0001",
            cid,
            &pk,
            4,
            json!([{"method": "credit", "amount": "2600"}]),
        ),
    )
    .await?;
    assert_eq!(
        (st, e["error"]["code"].as_str()),
        (StatusCode::BAD_REQUEST, Some("CREDIT_LIMIT_EXCEEDED"))
    );

    // Mixte : 4 bouteilles = 2600 → 1000 mobile money + 1600 à crédit (sans caisse requise).
    let (st, v) = sell(
        &c,
        &seller,
        depot,
        credit_sale(
            "vente-cr-0002",
            cid,
            &pk,
            4,
            json!([
                {"method": "mobile_money", "amount": "1000"}, {"method": "credit", "amount": "1600"}
            ]),
        ),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    assert_eq!(
        (v["customer_id"].clone(), v["cash_session_id"].clone()),
        (json!(cid), Value::Null)
    );
    assert_eq!(balance(&c, &seller, cid).await?, "1600");
    // Encours restant 400 : 1 bouteille (650) à crédit refusée, stock intact.
    let (st, _) = sell(
        &c,
        &seller,
        depot,
        credit_sale(
            "vente-cr-0003",
            cid,
            &pk,
            1,
            json!([{"method": "credit", "amount": "650"}]),
        ),
    )
    .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    let qty: i64 = sqlx::query_scalar("SELECT quantity_base FROM stock_items")
        .fetch_one(&c.db)
        .await?;
    assert_eq!(qty, 96);

    // Règlement espèces 600 : caisse requise, plafonné au solde, idempotent.
    let pay_url = format!("/customers/{cid}/payments");
    let pay = |key: &str, amount: &str, method: &str| json!({"idempotency_key": key, "depot_id": depot, "method": method, "amount": amount});
    let (st, e) = c
        .call(
            Method::POST,
            &pay_url,
            &seller,
            Some(pay("regl-0000001", "600", "cash")),
        )
        .await?;
    assert_eq!(
        (st, e["error"]["code"].as_str()),
        (StatusCode::BAD_REQUEST, Some("CASH_SESSION_REQUIRED"))
    );
    let (_, s) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/cash-sessions"),
            &seller,
            Some(json!({"opening_float": "0"})),
        )
        .await?;
    let (st, _) = c
        .call(
            Method::POST,
            &pay_url,
            &seller,
            Some(pay("regl-0000002", "1601", "cash")),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "règlement > solde dû");
    let (st, _) = c
        .call(
            Method::POST,
            &pay_url,
            &seller,
            Some(pay("regl-0000003", "600", "credit")),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    let (st, v) = c
        .call(
            Method::POST,
            &pay_url,
            &seller,
            Some(pay("regl-0000004", "600", "cash")),
        )
        .await?;
    assert_eq!(
        (st, v["balance"].as_str()),
        (StatusCode::CREATED, Some("1000"))
    );
    let (st, v) = c
        .call(
            Method::POST,
            &pay_url,
            &seller,
            Some(pay("regl-0000004", "600", "cash")),
        )
        .await?;
    assert_eq!(
        (st, v["balance"].as_str()),
        (StatusCode::OK, Some("1000")),
        "rejeu sans double écriture"
    );
    let (_, s) = c
        .call(
            Method::GET,
            &format!("/cash-sessions/{}", id_of(&s)?),
            &seller,
            None,
        )
        .await?;
    assert_eq!(s["current_cash"].as_str(), Some("600"));

    // Annulation de la vente mixte : la part à crédit (1600) est recréditée → avoir de 600.
    let (st, _) = c
        .call(
            Method::POST,
            &format!("/sales/{}/cancel", v_id(&c, &admin, depot).await?),
            &admin,
            Some(json!({"reason": "erreur client"})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(balance(&c, &seller, cid).await?, "-600");

    // Grand livre (plus récent d'abord) = Σ solde.
    let (_, l) = c
        .call(
            Method::GET,
            &format!("/customers/{cid}/ledger"),
            &seller,
            None,
        )
        .await?;
    let entries: Vec<(&str, &str)> = l["items"]
        .as_array()
        .ok_or("items")?
        .iter()
        .filter_map(|e| Some((e["entry_type"].as_str()?, e["amount"].as_str()?)))
        .collect();
    assert_eq!(
        entries,
        [
            ("sale_cancel", "-1600"),
            ("payment", "-600"),
            ("sale_credit", "1600")
        ]
    );
    // Noms joints : opérateur et numéro de la vente liée (crédit et annulation).
    let items = l["items"].as_array().ok_or("items")?;
    assert!(items.iter().all(|e| e["user_name"].is_string()));
    assert!(
        items[0]["sale_number"]
            .as_str()
            .is_some_and(|n| n.contains("-V"))
    );
    assert_eq!(items[0]["sale_number"], items[2]["sale_number"]);
    assert_eq!(items[1]["sale_number"], Value::Null);
    let (_, l) = c
        .call(Method::GET, "/customers?with_balance=true", &seller, None)
        .await?;
    assert_eq!(
        l["items"].as_array().map(Vec::len),
        Some(0),
        "un avoir n'est pas une créance"
    );
    assert!(
        sqlx::query("DELETE FROM customer_ledger")
            .execute(&c.db)
            .await
            .is_err()
    );

    // Client désactivé : plus de vente rattachée.
    c.call(
        Method::PATCH,
        &format!("/customers/{cid}"),
        &admin,
        Some(json!({"is_active": false})),
    )
    .await?;
    let (st, _) = sell(
        &c,
        &seller,
        depot,
        credit_sale(
            "vente-cr-0004",
            cid,
            &pk,
            1,
            json!([{"method": "mobile_money", "amount": "650"}]),
        ),
    )
    .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    Ok(())
}

/// Id de la seule vente terminée du dépôt.
async fn v_id(c: &Ctx, admin: &str, depot: Uuid) -> R<String> {
    let (_, l) = c
        .call(Method::GET, &format!("/depots/{depot}/sales"), admin, None)
        .await?;
    Ok(l["items"][0]["id"].as_str().unwrap_or_default().to_string())
}
