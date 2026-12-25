//! Ventes POS : totaux exacts, sortie de stock + déconditionnement, coût CUMP, paiements,
//! idempotence, droits.
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

struct Shop {
    depot: Uuid,
    bouteille: String,
    casier: String,
    livraison: String,
}

/// Dépôt D1, bière (bouteille 650/600, casier 24 à 14 400 gros), service livraison,
/// stock initial : 2 casiers achetés 12 000 l'unité (CUMP 500 / bouteille).
async fn shop(c: &Ctx, admin: &str) -> R<Shop> {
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
            "sku": "BRA", "name": "Bière",
            "base_unit": {"name": "bouteille", "price_retail": "650"},
            "packagings": [{"name": "casier", "units_per_package": 24, "price_wholesale": "14400"}]
        })))
        .await?;
    let (_, s) = c
        .call(
            Method::POST,
            "/products",
            admin,
            Some(json!({
                "sku": "LIV", "name": "Livraison", "kind": "service",
                "base_unit": {"name": "prestation", "price_retail": "1000"}
            })),
        )
        .await?;
    let id = |v: &Value, i: usize| {
        v["packagings"][i]["id"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    };
    let shop = Shop {
        depot,
        bouteille: id(&p, 0),
        casier: id(&p, 1),
        livraison: id(&s, 0),
    };
    let (st, r) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/stock/adjustments"),
            admin,
            Some(json!({
                "idempotency_key": "stock-init-01", "reason": "stock initial",
                "lines": [{"packaging_id": shop.casier, "quantity": 2, "unit_cost": "12000"}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{r}");
    open_cash(c, admin, depot, "0").await?;
    Ok(shop)
}

/// Ouvre la session de caisse de l'utilisateur (requise pour encaisser des espèces).
async fn open_cash(c: &Ctx, token: &str, depot: Uuid, float: &str) -> R<Value> {
    c.fund_safe(depot, float).await?;
    let (st, s) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/cash-sessions"),
            token,
            Some(json!({"opening_float": float})),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{s}");
    Ok(s)
}

fn sale(key: &str, lines: Value, payments: Value) -> Value {
    json!({"customer_id": common::WALK_IN, "idempotency_key": key, "lines": lines, "payments": payments})
}

#[sqlx::test]
async fn retail_sale_with_unpack_and_change(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (seller_id, seller) = c.user("caissier", Role::Staff).await?;
    let s = shop(&c, &admin).await?;
    c.call(
        Method::PATCH,
        &format!("/users/{seller_id}"),
        &admin,
        Some(json!({"depot_ids": [s.depot]})),
    )
    .await?;
    open_cash(&c, &seller, s.depot, "5000").await?;

    // 3 bouteilles (déconditionne 1 casier) + 1 livraison (service, sans stock).
    // Total 3×650 + 1000 = 2950 ; payé 2000 mobile money + 1000 espèces → monnaie 50.
    let (st, v) = c
        .call(Method::POST, &format!("/depots/{}/sales", s.depot), &seller, Some(sale(
            "vente-pos-0001",
            json!([{"packaging_id": s.bouteille, "quantity": 3}, {"packaging_id": s.livraison, "quantity": 1}]),
            json!([{"method": "mobile_money", "amount": "2000", "reference": "MM123"}, {"method": "cash", "amount": "1000"}]),
        )))
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    assert_eq!(
        v["number"],
        "D1-V2026-000001".replace("2026", &chrono::Utc::now().format("%Y").to_string())
    );
    assert_eq!(
        (v["subtotal"].as_str(), v["total"].as_str()),
        (Some("2950"), Some("2950"))
    );
    assert_eq!(
        (v["paid_total"].as_str(), v["change_due"].as_str()),
        (Some("3000"), Some("50"))
    );
    assert_eq!(v["seller_id"], json!(seller_id));
    // Coût au CUMP (500 / bouteille) : 3 × 500 ; service : 0.
    assert_eq!(v["cost_total"], "1500");
    assert_eq!(v["lines"][0]["cost_amount"], "1500");
    assert_eq!(v["lines"][1]["cost_amount"], "0");
    assert_eq!(v["payments"].as_array().map(Vec::len), Some(2));

    let (_, stock) = c
        .call(
            Method::GET,
            &format!("/depots/{}/stock", s.depot),
            &admin,
            None,
        )
        .await?;
    let balances: Vec<(String, i64)> = stock["items"][0]["balances"]
        .as_array()
        .ok_or("balances")?
        .iter()
        .map(|b| {
            (
                b["name"].as_str().unwrap_or_default().into(),
                b["quantity"].as_i64().unwrap_or(-1),
            )
        })
        .collect();
    assert_eq!(balances, [("casier".into(), 1), ("bouteille".into(), 21)]);

    // Mouvements rattachés à la vente.
    let refs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM stock_movements WHERE reference_type = 'sale' AND reference_id = $1",
    )
    .bind(v["id"].as_str().ok_or("id")?)
    .fetch_one(&c.db)
    .await?;
    assert_eq!(refs, 3, "unpack -casier, unpack +24, sale -3");

    // Numérotation séquentielle + lecture.
    let (_, v2) = c
        .call(
            Method::POST,
            &format!("/depots/{}/sales", s.depot),
            &seller,
            Some(sale(
                "vente-pos-0002",
                json!([{"packaging_id": s.bouteille, "quantity": 1}]),
                json!([{"method": "cash", "amount": "650"}]),
            )),
        )
        .await?;
    assert!(
        v2["number"]
            .as_str()
            .unwrap_or_default()
            .ends_with("-000002")
    );
    let (st, g) = c
        .call(
            Method::GET,
            &format!("/sales/{}", v2["id"].as_str().unwrap_or_default()),
            &seller,
            None,
        )
        .await?;
    assert_eq!((st, g["total"].as_str()), (StatusCode::OK, Some("650")));
    let (_, l) = c
        .call(
            Method::GET,
            &format!("/depots/{}/sales", s.depot),
            &seller,
            None,
        )
        .await?;
    assert_eq!(l["items"].as_array().map(Vec::len), Some(2));
    Ok(())
}

#[sqlx::test]
async fn wholesale_and_discount_rules(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    let url = format!("/depots/{}/sales", s.depot);

    // Gros : 1 casier 14 400 − remise 400 = 14 000 (remise autorisée à l'Admin).
    let (st, v) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(json!({"customer_id": common::WALK_IN,
                "idempotency_key": "vente-gros-01", "price_type": "wholesale",
                "lines": [{"packaging_id": s.casier, "quantity": 1, "discount": "400"}],
                "payments": [{"method": "bank_transfer", "amount": "14000"}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    assert_eq!(
        (
            v["subtotal"].as_str(),
            v["discount_total"].as_str(),
            v["total"].as_str()
        ),
        (Some("14400"), Some("400"), Some("14000"))
    );
    assert_eq!(v["cost_total"], "12000", "1 casier au CUMP");

    // Casier sans prix détail → 400.
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(sale(
                "vente-detail-x",
                json!([{"packaging_id": s.casier, "quantity": 1}]),
                json!([{"method": "cash", "amount": "99999"}]),
            )),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);

    // Remise par un Staff → 403.
    let (staff_id, staff) = c.user("vendeur", Role::Staff).await?;
    c.call(
        Method::PATCH,
        &format!("/users/{staff_id}"),
        &admin,
        Some(json!({"depot_ids": [s.depot]})),
    )
    .await?;
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &staff,
            Some(sale(
                "vente-remise1",
                json!([{"packaging_id": s.bouteille, "quantity": 1, "discount": "50"}]),
                json!([{"method": "cash", "amount": "600"}]),
            )),
        )
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    Ok(())
}

#[sqlx::test]
async fn mixed_sale_prices_each_line_by_its_packaging(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    let url = format!("/depots/{}/sales", s.depot);

    // Mixte : 2 bouteilles au détail (2 × 650) + 1 casier au gros (14 400) = 15 700.
    let (st, v) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(json!({"customer_id": common::WALK_IN,
                "idempotency_key": "vente-mixte-01", "price_type": "mixed",
                "lines": [
                    {"packaging_id": s.bouteille, "quantity": 2},
                    {"packaging_id": s.casier, "quantity": 1}
                ],
                "payments": [{"method": "bank_transfer", "amount": "15700"}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    assert_eq!(v["price_type"], "mixed");
    assert_eq!(
        (v["subtotal"].as_str(), v["total"].as_str()),
        (Some("15700"), Some("15700"))
    );
    Ok(())
}

#[sqlx::test]
async fn payment_and_stock_failures_leave_nothing(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    let url = format!("/depots/{}/sales", s.depot);
    let one = json!([{"packaging_id": s.bouteille, "quantity": 1}]);

    for (label, lines, payments, code) in [
        (
            "paiement insuffisant",
            one.clone(),
            json!([{"method": "cash", "amount": "600"}]),
            "BAD_REQUEST",
        ),
        (
            "monnaie sur carte",
            one.clone(),
            json!([{"method": "card", "amount": "700"}]),
            "BAD_REQUEST",
        ),
        (
            "montant en nombre JSON",
            one.clone(),
            json!([{"method": "cash", "amount": 650}]),
            "BAD_REQUEST",
        ),
        (
            "montant nul",
            one.clone(),
            json!([{"method": "cash", "amount": "0"}, {"method": "cash", "amount": "650"}]),
            "BAD_REQUEST",
        ),
        (
            "stock insuffisant",
            json!([{"packaging_id": s.bouteille, "quantity": 49}]),
            json!([{"method": "cash", "amount": "31850"}]),
            "INSUFFICIENT_STOCK",
        ),
    ] {
        let (st, e) = c
            .call(
                Method::POST,
                &url,
                &admin,
                Some(sale(&format!("ko-{label}"), lines, payments)),
            )
            .await?;
        assert_eq!(
            (st, e["error"]["code"].as_str()),
            (StatusCode::BAD_REQUEST, Some(code)),
            "{label}: {e}"
        );
    }

    let sales: i64 = sqlx::query_scalar("SELECT count(*) FROM sales")
        .fetch_one(&c.db)
        .await?;
    let counters: i64 = sqlx::query_scalar("SELECT count(*) FROM document_counters")
        .fetch_one(&c.db)
        .await?;
    let (_, stock) = c
        .call(
            Method::GET,
            &format!("/depots/{}/stock", s.depot),
            &admin,
            None,
        )
        .await?;
    assert_eq!((sales, counters), (0, 0), "aucune vente ni numéro consommé");
    assert_eq!(stock["items"][0]["quantity_base"], 48);
    Ok(())
}

#[sqlx::test]
async fn idempotent_sale_and_access(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    let url = format!("/depots/{}/sales", s.depot);
    let body = sale(
        "offline-sale-77",
        json!([{"packaging_id": s.bouteille, "quantity": 2}]),
        json!([{"method": "cash", "amount": "1300"}]),
    );

    let (s1, v1) = c
        .call(Method::POST, &url, &admin, Some(body.clone()))
        .await?;
    let (s2, v2) = c.call(Method::POST, &url, &admin, Some(body)).await?;
    assert_eq!((s1, s2), (StatusCode::CREATED, StatusCode::OK));
    assert_eq!(v1, v2);
    let sales: i64 = sqlx::query_scalar("SELECT count(*) FROM sales")
        .fetch_one(&c.db)
        .await?;
    assert_eq!(sales, 1);

    // Utilisateur sans accès au dépôt : 403 à la création, 404 en lecture directe.
    let (_, outsider) = c.user("autre", Role::Staff).await?;
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &outsider,
            Some(sale(
                "outsider-001",
                json!([{"packaging_id": s.bouteille, "quantity": 1}]),
                json!([{"method": "cash", "amount": "650"}]),
            )),
        )
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, _) = c
        .call(
            Method::GET,
            &format!("/sales/{}", v1["id"].as_str().unwrap_or_default()),
            &outsider,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::NOT_FOUND);
    Ok(())
}

/// Résumé du stock du 1er produit : (soldes par conditionnement, total, valeur).
async fn stock_of(c: &Ctx, admin: &str, depot: Uuid) -> R<(Vec<(String, i64)>, i64, String)> {
    let (_, l) = c
        .call(Method::GET, &format!("/depots/{depot}/stock"), admin, None)
        .await?;
    let it = &l["items"][0];
    let balances = it["balances"]
        .as_array()
        .ok_or("balances")?
        .iter()
        .map(|b| {
            (
                b["name"].as_str().unwrap_or_default().to_string(),
                b["quantity"].as_i64().unwrap_or(-1),
            )
        })
        .collect();
    Ok((
        balances,
        it["quantity_base"].as_i64().unwrap_or(-1),
        it["stock_value"].as_str().unwrap_or_default().to_string(),
    ))
}

#[sqlx::test]
async fn cancel_returns_stock_at_original_cost(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;

    // Vente : 3 bouteilles (ouvre 1 casier, coût 3 × 500) + livraison (service).
    let (_, v) = c
        .call(Method::POST, &format!("/depots/{}/sales", s.depot), &admin, Some(sale(
            "vente-annul-01",
            json!([{"packaging_id": s.bouteille, "quantity": 3}, {"packaging_id": s.livraison, "quantity": 1}]),
            json!([{"method": "cash", "amount": "2950"}]),
        )))
        .await?;
    let sale_id = v["id"].as_str().ok_or("id")?.to_string();
    assert_eq!(
        stock_of(&c, &admin, s.depot).await?,
        (
            vec![("casier".into(), 1), ("bouteille".into(), 21)],
            45,
            "22500".into()
        )
    );

    // Entrée à un autre coût entre-temps : le CUMP change (24 × 600).
    c.call(
        Method::POST,
        &format!("/depots/{}/stock/adjustments", s.depot),
        &admin,
        Some(json!({
            "idempotency_key": "entree-x-0001", "reason": "achat",
            "lines": [{"packaging_id": s.bouteille, "quantity": 24, "unit_cost": "600"}]
        })),
    )
    .await?;
    assert_eq!(stock_of(&c, &admin, s.depot).await?.2, "36900");

    // Droits et validation.
    let (staff_id, staff) = c.user("vendeur", Role::Staff).await?;
    c.call(
        Method::PATCH,
        &format!("/users/{staff_id}"),
        &admin,
        Some(json!({"depot_ids": [s.depot]})),
    )
    .await?;
    let url = format!("/sales/{sale_id}/cancel");
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &staff,
            Some(json!({"reason": "erreur"})),
        )
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, _) = c
        .call(Method::POST, &url, &admin, Some(json!({"reason": "  "})))
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);

    // Annulation : retour des 3 bouteilles au coût d'origine exact (1500), pas au CUMP courant.
    let (st, a) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(json!({"reason": "erreur de saisie"})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{a}");
    assert_eq!(
        (a["status"].as_str(), a["cancel_reason"].as_str()),
        (Some("cancelled"), Some("erreur de saisie"))
    );
    assert!(a["cancelled_at"].is_string());
    // Les bouteilles reviennent en vrac (le casier ouvert n'est pas reconstitué).
    assert_eq!(
        stock_of(&c, &admin, s.depot).await?,
        (
            vec![("casier".into(), 1), ("bouteille".into(), 48)],
            72,
            "38400".into()
        )
    );

    // Double annulation refusée ; une seule ligne de mouvement (le service n'en génère pas).
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(json!({"reason": "encore"})),
        )
        .await?;
    assert_eq!(st, StatusCode::CONFLICT);
    let moves: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM stock_movements WHERE movement_type = 'sale_cancel'",
    )
    .fetch_one(&c.db)
    .await?;
    assert_eq!(moves, 1);
    let audits: Vec<String> =
        sqlx::query_scalar("SELECT action FROM audit_logs WHERE action LIKE 'sale.%'")
            .fetch_all(&c.db)
            .await?;
    assert_eq!(audits, ["sale.cancel"]);
    Ok(())
}

#[sqlx::test]
async fn cancel_wholesale_keeps_packaging_and_scope(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    let (_, v) = c
        .call(
            Method::POST,
            &format!("/depots/{}/sales", s.depot),
            &admin,
            Some(json!({"customer_id": common::WALK_IN,
                "idempotency_key": "vente-gros-02", "price_type": "wholesale",
                "lines": [{"packaging_id": s.casier, "quantity": 2}],
                "payments": [{"method": "bank_transfer", "amount": "28800"}]
            })),
        )
        .await?;
    assert_eq!(stock_of(&c, &admin, s.depot).await?.1, 0);
    let sale_id = v["id"].as_str().ok_or("id")?.to_string();

    // Superuser sans accès au dépôt : 404 (existence non révélée).
    let (_, sup) = c.user("chef", Role::Superuser).await?;
    let (st, _) = c
        .call(
            Method::POST,
            &format!("/sales/{sale_id}/cancel"),
            &sup,
            Some(json!({"reason": "x"})),
        )
        .await?;
    assert_eq!(st, StatusCode::NOT_FOUND);

    let (st, _) = c
        .call(
            Method::POST,
            &format!("/sales/{sale_id}/cancel"),
            &admin,
            Some(json!({"reason": "client parti"})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(
        stock_of(&c, &admin, s.depot).await?,
        (vec![("casier".into(), 2)], 48, "24000".into())
    );
    Ok(())
}

#[sqlx::test]
async fn history_filters_and_names(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    let url = format!("/depots/{}/sales", s.depot);
    for key in ["histo-vente-01", "histo-vente-02"] {
        let (st, v) = c
            .call(
                Method::POST,
                &url,
                &admin,
                Some(sale(
                    key,
                    json!([{"packaging_id": s.bouteille, "quantity": 1}]),
                    json!([{"method": "cash", "amount": "650"}]),
                )),
            )
            .await?;
        assert_eq!(st, StatusCode::CREATED, "{v}");
    }
    let (_, all) = c.call(Method::GET, &url, &admin, None).await?;
    let items = all["items"].as_array().ok_or("items")?;
    assert_eq!(items.len(), 2);
    // Plus récente d'abord ; noms joints, pas de coût dans l'historique.
    let last = &items[0];
    assert!(last["number"].as_str().ok_or("n")?.ends_with("000002"));
    assert_eq!(last["seller_name"], "admin");
    assert_eq!(last["customer_name"], "Passager");
    assert!(last.get("cost_total").is_none());
    let first_id = items[1]["id"].as_str().ok_or("id")?.to_string();

    let (st, v) = c
        .call(
            Method::POST,
            &format!("/sales/{first_id}/cancel"),
            &admin,
            Some(json!({"reason": "erreur de saisie"})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["cancelled_by_name"], "admin");
    assert_eq!(v["lines"][0]["product_name"], "Bière");
    assert_eq!(v["lines"][0]["packaging_name"], "bouteille");

    let count = |v: &Value| v["items"].as_array().map(Vec::len);
    let (_, done) = c
        .call(
            Method::GET,
            &format!("{url}?status=completed"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(count(&done), Some(1));
    let (_, cancelled) = c
        .call(
            Method::GET,
            &format!("{url}?status=cancelled"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(count(&cancelled), Some(1));
    assert_eq!(cancelled["items"][0]["id"], json!(first_id));
    let (_, found) = c
        .call(
            Method::GET,
            &format!("{url}?q=v{}-000002", chrono::Utc::now().format("%Y")),
            &admin,
            None,
        )
        .await?;
    assert_eq!(count(&found), Some(1));
    let (_, none) = c
        .call(Method::GET, &format!("{url}?q=zzz"), &admin, None)
        .await?;
    assert_eq!(count(&none), Some(0));
    let (st, _) = c
        .call(Method::GET, &format!("{url}?status=open"), &admin, None)
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    Ok(())
}

/// Vente de passage : téléphone seul, sans compte.
fn walk_in_body(key: &str, packaging: &str, phone: &str, payments: Value) -> Value {
    json!({
        "walk_in": {"phone": phone},
        "idempotency_key": key,
        "lines": [{"packaging_id": packaging, "quantity": 1}],
        "payments": payments,
    })
}

#[sqlx::test]
async fn walk_in_sale_requires_phone_and_reuses_fiche(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let s = shop(&c, &admin).await?;
    let url = format!("/depots/{}/sales", s.depot);
    let cash = json!([{"method": "cash", "amount": "650"}]);

    // Ni client, ni passage : refusé.
    let (st, e) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(json!({
                "idempotency_key": "walkin-none-01",
                "lines": [{"packaging_id": s.bouteille, "quantity": 1}],
                "payments": cash,
            })),
        )
        .await?;
    assert_eq!(
        (st, e["error"]["code"].as_str()),
        (StatusCode::BAD_REQUEST, Some("CUSTOMER_REQUIRED"))
    );

    // Téléphone absent ou invalide : refusé.
    let (st, e) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(walk_in_body(
                "walkin-bad-0001",
                &s.bouteille,
                "abc",
                cash.clone(),
            )),
        )
        .await?;
    assert_eq!(
        (st, e["error"]["code"].as_str()),
        (StatusCode::BAD_REQUEST, Some("WALK_IN_PHONE_REQUIRED"))
    );

    // Même personne, formats de numéro différents : une seule fiche.
    let (st, v1) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(walk_in_body(
                "walkin-first-01",
                &s.bouteille,
                "+225 07 00 00 01",
                cash.clone(),
            )),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{v1}");
    let (st, v2) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(walk_in_body(
                "walkin-second-01",
                &s.bouteille,
                "22507000001",
                cash.clone(),
            )),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{v2}");
    assert_eq!(v1["walk_in"], true);
    assert_eq!(v1["customer_id"], v2["customer_id"]);
    assert_eq!(v1["customer_name"], "Client de passage");

    // Passage sans compte : pas de crédit.
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(walk_in_body(
                "walkin-credit-01",
                &s.bouteille,
                "22507000001",
                json!([{"method": "credit", "amount": "650"}]),
            )),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);

    // Annulation : le grand livre du passage reste à zéro.
    let cust = v1["customer_id"].as_str().ok_or("customer_id")?.to_string();
    let (st, v) = c
        .call(
            Method::POST,
            &format!("/sales/{}/cancel", v1["id"].as_str().ok_or("id")?),
            &admin,
            Some(json!({"reason": "erreur de saisie"})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    let (_, fiche) = c
        .call(Method::GET, &format!("/customers/{cust}"), &admin, None)
        .await?;
    assert_eq!(
        fiche["balance"].as_str().unwrap_or("x").parse::<f64>()?,
        0.0
    );
    Ok(())
}
