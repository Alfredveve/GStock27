//! Consignes branchées sur ventes, annulations et achats.
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

/// Quantité d'un emballage (par code) dans une réponse de soldes.
fn qty(b: &Value, code: &str) -> i64 {
    b["items"]
        .as_array()
        .and_then(|a| a.iter().find(|i| i["code"] == code))
        .and_then(|i| i["quantity"].as_i64())
        .unwrap_or(0)
}

async fn get(c: &Ctx, token: &str, url: &str) -> R<Value> {
    Ok(c.call(Method::GET, url, token, None).await?.1)
}

/// (vides CAS, vides BTL) du dépôt.
async fn empties(c: &Ctx, token: &str, depot: Uuid) -> R<(i64, i64)> {
    let b = get(c, token, &format!("/depots/{depot}/containers")).await?;
    Ok((qty(&b, "CAS"), qty(&b, "BTL")))
}

fn sale(key: &str, pk: &str, n: i64, cash: &str, returned: Value) -> Value {
    json!({"walk_in": {"phone": "0611111111"}, "idempotency_key": key, "lines": [{"packaging_id": pk, "quantity": n}],
           "price_type": "wholesale",
           "payments": [{"method": "cash", "amount": cash}], "containers_returned": returned})
}

struct World {
    depot: Uuid,
    crate_: String,
    cas: Uuid,
    btl: Uuid,
}

/// Dépôt, caisse ouverte, bière (bouteille 500 / casier 24 à 11000), 5 casiers en stock,
/// emballages CAS (1500) et BTL (100), composition casier → 1 CAS + 24 BTL.
async fn world(c: &Ctx, admin: &str) -> R<World> {
    let (_, d) = c
        .call(
            Method::POST,
            "/depots",
            admin,
            Some(json!({"code": "D1", "name": "Central"})),
        )
        .await?;
    let depot = id_of(&d)?;
    let (st, s) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/cash-sessions"),
            admin,
            Some(json!({"opening_float": "0"})),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{s}");
    let (st, p) = c
        .call(
            Method::POST,
            "/products",
            admin,
            Some(json!({
                "sku": "BRA", "name": "Bière",
                "base_unit": {"name": "bouteille", "price_retail": "500"},
                "packagings": [{"name": "casier", "units_per_package": 24, "price_wholesale": "11000"}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{p}");
    let product = id_of(&p)?;
    let crate_ = p["packagings"]
        .as_array()
        .and_then(|a| a.iter().find(|x| x["name"] == "casier"))
        .and_then(|x| x["id"].as_str())
        .unwrap_or_default()
        .to_string();
    c.call(
        Method::POST,
        &format!("/depots/{depot}/stock/adjustments"),
        admin,
        Some(json!({"idempotency_key": "stock-init-01", "reason": "init",
                    "lines": [{"packaging_id": crate_, "quantity": 5, "unit_cost": "9000"}]})),
    )
    .await?;
    let mut ids = Vec::new();
    for (code, price) in [("CAS", "1500"), ("BTL", "100")] {
        let (_, v) = c
            .call(
                Method::POST,
                "/containers",
                admin,
                Some(json!({"code": code, "name": code, "deposit_price": price})),
            )
            .await?;
        ids.push(id_of(&v)?);
    }
    let (st, _) = c
        .call(
            Method::PUT,
            &format!("/products/{product}/packagings/{crate_}/containers"),
            admin,
            Some(json!({"items": [{"container_id": ids[0], "quantity": 1},
                                  {"container_id": ids[1], "quantity": 24}]})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK);
    Ok(World {
        depot,
        crate_,
        cas: ids[0],
        btl: ids[1],
    })
}

#[sqlx::test]
async fn sales_charge_deposit_or_customer_balance(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let w = world(&c, &admin).await?;
    let url = format!("/depots/{}/sales", w.depot);

    // 1. Anonyme, échange complet (1 casier rendu) : pas de consigne.
    let (st, s1) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(sale(
                "vente-000001",
                &w.crate_,
                1,
                "11000",
                json!([{"packaging_id": w.crate_, "quantity": 1}]),
            )),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{s1}");
    assert_eq!(s1["deposit_total"].as_str(), Some("0"));
    assert_eq!(s1["containers"].as_array().map(Vec::len), Some(2));
    assert_eq!(empties(&c, &admin, w.depot).await?, (1, 24));

    // 2. Anonyme, 10 bouteilles rendues : consigne 1×1500 + 14×100 = 2900.
    let ret = json!([{"container_id": w.btl, "quantity": 10}]);
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(sale("vente-000002", &w.crate_, 1, "11000", ret.clone())),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "consigne non payée");
    let (st, s2) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(sale("vente-000003", &w.crate_, 1, "14000", ret)),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{s2}");
    assert_eq!(
        (
            s2["total"].as_str(),
            s2["deposit_total"].as_str(),
            s2["change_due"].as_str()
        ),
        (Some("11000"), Some("2900"), Some("100"))
    );
    assert_eq!(empties(&c, &admin, w.depot).await?, (1, 34));

    // 3. Anonyme : rendre plus que vendu est refusé.
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(sale(
                "vente-000004",
                &w.crate_,
                1,
                "20000",
                json!([{"container_id": w.cas, "quantity": 2}]),
            )),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);

    // 4. Client identifié : 2 casiers, 1 casier rendu → solde 1 CAS + 24 BTL, sans consigne.
    let (_, cu) = c
        .call(
            Method::POST,
            "/customers",
            &admin,
            Some(json!({"phone": "0600000000", "code": "C1", "name": "Bar"})),
        )
        .await?;
    let customer = id_of(&cu)?;
    let mut body = sale(
        "vente-000005",
        &w.crate_,
        2,
        "22000",
        json!([{"packaging_id": w.crate_, "quantity": 1}]),
    );
    body["customer_id"] = json!(customer);
    body["walk_in"] = Value::Null;
    let (st, s4) = c.call(Method::POST, &url, &admin, Some(body)).await?;
    assert_eq!(
        (st, s4["deposit_total"].as_str()),
        (StatusCode::CREATED, Some("0")),
        "{s4}"
    );
    let cust_url = format!("/customers/{customer}/containers");
    let b = get(&c, &admin, &cust_url).await?;
    assert_eq!((qty(&b, "CAS"), qty(&b, "BTL")), (1, 24));
    assert_eq!(empties(&c, &admin, w.depot).await?, (2, 58));

    // Le client rend ensuite son casier vide, puis la vente est annulée : le manque au solde
    // client est repris sur les vides du dépôt.
    let (st, _) = c
        .call(
            Method::POST,
            &format!("/depots/{}/containers/movements", w.depot),
            &admin,
            Some(
                json!({"idempotency_key": "emb-retour-01", "movement_type": "customer_return",
                        "customer_id": customer,
                        "lines": [{"packaging_id": w.crate_, "quantity": 1}]}),
            ),
        )
        .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(empties(&c, &admin, w.depot).await?, (3, 82));
    // Journal : noms joints (emballage, client, opérateur, document lié).
    let (_, log) = c
        .call(
            Method::GET,
            &format!("/depots/{}/containers/movements", w.depot),
            &admin,
            None,
        )
        .await?;
    let items = log["items"].as_array().cloned().unwrap_or_default();
    assert!(
        items
            .iter()
            .all(|m| m["container_name"].is_string() && m["user_name"].is_string())
    );
    assert!(items[0]["customer_name"].is_string());
    assert!(items.iter().any(|m| {
        m["document_number"]
            .as_str()
            .is_some_and(|n| n.contains("-V"))
    }));
    let (st, v) = c
        .call(
            Method::POST,
            &format!("/sales/{}/cancel", id_of(&s4)?),
            &admin,
            Some(json!({"reason": "erreur"})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    let b = get(&c, &admin, &cust_url).await?;
    assert_eq!((qty(&b, "CAS"), qty(&b, "BTL")), (0, 0));
    assert_eq!(empties(&c, &admin, w.depot).await?, (1, 34));

    // Annulation anonyme : vides d'échange rendus, consigne remboursée avec les espèces.
    let (st, _) = c
        .call(
            Method::POST,
            &format!("/sales/{}/cancel", id_of(&s2)?),
            &admin,
            Some(json!({"reason": "erreur"})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(empties(&c, &admin, w.depot).await?, (1, 24));
    let cs = get(&c, &admin, "/cash-sessions/current").await?;
    let cash = cs["current_cash"]
        .as_str()
        .or(cs["session"]["current_cash"].as_str());
    assert_eq!(cash, Some("11000"), "{cs}");
    Ok(())
}

#[sqlx::test]
async fn purchase_receives_and_returns_containers(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let w = world(&c, &admin).await?;
    // Vides disponibles : 1 casier complet rendu par un client anonyme.
    c.call(
        Method::POST,
        &format!("/depots/{}/sales", w.depot),
        &admin,
        Some(sale(
            "vente-000001",
            &w.crate_,
            1,
            "11000",
            json!([{"packaging_id": w.crate_, "quantity": 1}]),
        )),
    )
    .await?;
    let (_, su) = c
        .call(
            Method::POST,
            "/suppliers",
            &admin,
            Some(json!({"code": "F1", "name": "Brasserie"})),
        )
        .await?;
    let supplier = id_of(&su)?;
    let url = format!("/depots/{}/purchases", w.depot);
    let body = |key: &str, returned: i64| {
        json!({"idempotency_key": key, "supplier_id": supplier,
               "lines": [{"packaging_id": w.crate_, "quantity": 2, "unit_cost": "9000"}],
               "containers_returned": [{"packaging_id": w.crate_, "quantity": returned}]})
    };
    let (st, _) = c
        .call(Method::POST, &url, &admin, Some(body("achat-000001", 2)))
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "vides insuffisants");
    let (st, p) = c
        .call(Method::POST, &url, &admin, Some(body("achat-000002", 1)))
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{p}");
    assert_eq!(p["containers"].as_array().map(Vec::len), Some(4));
    let s = get(&c, &admin, &format!("/suppliers/{supplier}/containers")).await?;
    assert_eq!((qty(&s, "CAS"), qty(&s, "BTL")), (1, 24));
    assert_eq!(empties(&c, &admin, w.depot).await?, (0, 0));
    Ok(())
}

#[sqlx::test]
async fn anonymous_deposit_refund(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let w = world(&c, &admin).await?;
    let ops = format!("/depots/{}/containers/movements", w.depot);
    let refund = |key: &str| {
        json!({"idempotency_key": key, "movement_type": "deposit_refund",
               "lines": [{"packaging_id": w.crate_, "quantity": 1},
                         {"container_id": w.btl, "quantity": 2}]})
    };
    // Caisse vide : refus, rien n'est enregistré.
    let (st, e) = c
        .call(Method::POST, &ops, &admin, Some(refund("remb-00000001")))
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "{e}");
    assert_eq!(empties(&c, &admin, w.depot).await?, (0, 0));

    // Vente anonyme sans retour : 11000 + consigne 1500 + 24 × 100 = 14900.
    let (st, s) = c
        .call(
            Method::POST,
            &format!("/depots/{}/sales", w.depot),
            &admin,
            Some(sale("vente-000001", &w.crate_, 1, "14900", json!([]))),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{s}");

    // Le client rapporte le casier (1 CAS + 24 BTL) et 2 bouteilles : 1500 + 26 × 100 = 4100.
    let (st, r) = c
        .call(Method::POST, &ops, &admin, Some(refund("remb-00000002")))
        .await?;
    assert_eq!(st, StatusCode::OK, "{r}");
    assert_eq!(r["refund_amount"].as_str(), Some("4100"));
    assert_eq!(empties(&c, &admin, w.depot).await?, (1, 26));
    let session = get(&c, &admin, "/cash-sessions/current").await?;
    assert_eq!(
        session["current_cash"].as_str(),
        Some("10800"),
        "14900 − 4100"
    );
    let mv = get(
        &c,
        &admin,
        &format!("/cash-sessions/{}/movements", id_of(&session)?),
    )
    .await?;
    assert!(mv["items"].as_array().is_some_and(|m| {
        m.iter()
            .any(|x| x["movement_type"] == "deposit_refund" && x["amount"] == "-4100")
    }));
    assert!(
        c.audit_actions()
            .await?
            .contains(&"container.deposit_refund".to_string())
    );

    // Rejeu idempotent : même réponse, pas de second remboursement.
    let (st, r2) = c
        .call(Method::POST, &ops, &admin, Some(refund("remb-00000002")))
        .await?;
    assert_eq!(
        (st, &r2["operation_id"]),
        (StatusCode::OK, &r["operation_id"])
    );
    assert_eq!(
        get(&c, &admin, "/cash-sessions/current").await?["current_cash"].as_str(),
        Some("10800")
    );

    // Pas de tiers pour un remboursement de consigne.
    let mut bad = refund("remb-00000003");
    bad["customer_id"] = json!(Uuid::new_v4());
    let (st, _) = c.call(Method::POST, &ops, &admin, Some(bad)).await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    Ok(())
}
