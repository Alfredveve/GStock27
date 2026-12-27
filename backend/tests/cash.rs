//! Caisse : sessions, encaissement des ventes, apports/retraits, clôture avec écart,
//! remboursement à l'annulation, droits.
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

/// Dépôt + soda (bouteille 650) avec 100 bouteilles en stock. Renvoie (dépôt, conditionnement).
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

async fn sell(
    c: &Ctx,
    token: &str,
    depot: Uuid,
    pk: &str,
    key: &str,
    qty: i64,
    payments: Value,
) -> R<(StatusCode, Value)> {
    c.call(Method::POST, &format!("/depots/{depot}/sales"), token, Some(json!({"customer_id": common::WALK_IN, 
        "idempotency_key": key, "lines": [{"packaging_id": pk, "quantity": qty}], "payments": payments
    })))
    .await
}

fn cash(v: &Value) -> &str {
    v["current_cash"].as_str().unwrap_or_default()
}

#[sqlx::test]
async fn session_lifecycle(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (depot, pk) = setup(&c, &admin).await?;
    let (cashier_id, cashier) = c.user("caissier", Role::Staff).await?;
    c.call(
        Method::PATCH,
        &format!("/users/{cashier_id}"),
        &admin,
        Some(json!({"depot_ids": [depot]})),
    )
    .await?;

    // Ouverture avec fond de caisse ; une seule session ouverte par utilisateur.
    c.fund_safe(depot, "1000000").await?;
    let url = format!("/depots/{depot}/cash-sessions");
    let (st, s) = c
        .call(
            Method::POST,
            &url,
            &cashier,
            Some(json!({"opening_float": "10000"})),
        )
        .await?;
    assert_eq!((st, cash(&s)), (StatusCode::CREATED, "10000"));
    let sid = id_of(&s)?;
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &cashier,
            Some(json!({"opening_float": "0"})),
        )
        .await?;
    assert_eq!(st, StatusCode::CONFLICT);

    // Vente espèces : payé 1000, rendu 350 → +650 en caisse ; vente mobile money : rien.
    let (st, v) = sell(
        &c,
        &cashier,
        depot,
        &pk,
        "vente-cash-001",
        1,
        json!([{"method": "cash", "amount": "1000"}]),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    assert_eq!(v["cash_session_id"], json!(sid));
    let (st, _) = sell(
        &c,
        &cashier,
        depot,
        &pk,
        "vente-momo-001",
        2,
        json!([{"method": "mobile_money", "amount": "1300"}]),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let (_, s) = c
        .call(Method::GET, "/cash-sessions/current", &cashier, None)
        .await?;
    assert_eq!(cash(&s), "10650");

    // Retrait / apport (motif obligatoire, retrait borné par les espèces présentes).
    let mv = format!("/cash-sessions/{sid}/movements");
    let (st, s) = c
        .call(
            Method::POST,
            &mv,
            &cashier,
            Some(json!({"kind": "cash_out", "amount": "2000", "reason": "dépôt banque"})),
        )
        .await?;
    assert_eq!((st, cash(&s)), (StatusCode::OK, "8650"));
    let (st, _) = c
        .call(
            Method::POST,
            &mv,
            &cashier,
            Some(json!({"kind": "cash_out", "amount": "9000", "reason": "trop"})),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    let (st, _) = c
        .call(
            Method::POST,
            &mv,
            &cashier,
            Some(json!({"kind": "cash_in", "amount": "500", "reason": ""})),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "motif obligatoire");
    let (_, s) = c
        .call(
            Method::POST,
            &mv,
            &cashier,
            Some(json!({"kind": "cash_in", "amount": "500", "reason": "monnaie"})),
        )
        .await?;
    assert_eq!(cash(&s), "9150");

    // Clôture : compté 9100 → attendu 9150, écart −50.
    let (st, s) = c
        .call(
            Method::POST,
            &format!("/cash-sessions/{sid}/close"),
            &cashier,
            Some(json!({"counted_cash": "9100", "note": "pièce manquante"})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{s}");
    assert_eq!(
        (
            s["status"].as_str(),
            s["expected_cash"].as_str(),
            s["counted_cash"].as_str(),
            s["difference"].as_str()
        ),
        (Some("closed"), Some("9150"), Some("9100"), Some("-50"))
    );
    // Journal paginé : plus récent d'abord ; page 2 de taille 2 = les deux entrées du milieu.
    let (st, all) = c
        .call(
            Method::GET,
            &format!("/cash-sessions/{sid}/movements"),
            &cashier,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{all}");
    let kinds: Vec<&str> = all["items"]
        .as_array()
        .ok_or("mv")?
        .iter()
        .filter_map(|m| m["movement_type"].as_str())
        .collect();
    assert_eq!(kinds, ["cash_in", "cash_out", "sale", "opening_float"]);
    let (st, page) = c
        .call(
            Method::GET,
            &format!("/cash-sessions/{sid}/movements?limit=2&offset=1"),
            &cashier,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{page}");
    assert_eq!(
        (page["limit"].as_i64(), page["offset"].as_i64()),
        (Some(2), Some(1))
    );
    let mid: Vec<&str> = page["items"]
        .as_array()
        .ok_or("page")?
        .iter()
        .filter_map(|m| m["movement_type"].as_str())
        .collect();
    assert_eq!(mid, ["cash_out", "sale"]);
    // Totaux exacts par type, sur toute la session (indépendants de la pagination).
    let totals = s["totals"].as_array().ok_or("totals")?;
    assert_eq!(totals.len(), 4, "{s}");

    // Session clôturée : plus de mouvement, plus d'encaissement espèces.
    let (st, _) = c
        .call(
            Method::POST,
            &mv,
            &cashier,
            Some(json!({"kind": "cash_in", "amount": "1", "reason": "x"})),
        )
        .await?;
    assert_eq!(st, StatusCode::CONFLICT);
    let (st, e) = sell(
        &c,
        &cashier,
        depot,
        &pk,
        "vente-cash-002",
        1,
        json!([{"method": "cash", "amount": "650"}]),
    )
    .await?;
    assert_eq!(
        (st, e["error"]["code"].as_str()),
        (StatusCode::BAD_REQUEST, Some("CASH_SESSION_REQUIRED"))
    );

    let audits: Vec<String> =
        sqlx::query_scalar("SELECT action FROM audit_logs WHERE action LIKE 'cash.%' ORDER BY id")
            .fetch_all(&c.db)
            .await?;
    assert_eq!(audits, ["cash.out", "cash.in", "cash.close"]);
    // Réouverture possible après clôture.
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &cashier,
            Some(json!({"opening_float": "0"})),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED);
    Ok(())
}

#[sqlx::test]
async fn cancel_refunds_from_canceller_session(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (depot, pk) = setup(&c, &admin).await?;
    let (cashier_id, cashier) = c.user("caissier", Role::Staff).await?;
    c.call(
        Method::PATCH,
        &format!("/users/{cashier_id}"),
        &admin,
        Some(json!({"depot_ids": [depot]})),
    )
    .await?;
    let url = format!("/depots/{depot}/cash-sessions");
    let (_, cs) = c
        .call(
            Method::POST,
            &url,
            &cashier,
            Some(json!({"opening_float": "0"})),
        )
        .await?;

    // 2 bouteilles : 1000 espèces + 300 mobile money → 1000 en caisse.
    let (_, v) = sell(
        &c,
        &cashier,
        depot,
        &pk,
        "vente-mix-0001",
        2,
        json!([
            {"method": "cash", "amount": "1000"}, {"method": "mobile_money", "amount": "300"}
        ]),
    )
    .await?;
    let cancel = format!("/sales/{}/cancel", v["id"].as_str().unwrap_or_default());

    // L'Admin qui annule doit avoir une session ouverte, avec assez d'espèces.
    let (st, e) = c
        .call(
            Method::POST,
            &cancel,
            &admin,
            Some(json!({"reason": "erreur"})),
        )
        .await?;
    assert_eq!(
        (st, e["error"]["code"].as_str()),
        (StatusCode::BAD_REQUEST, Some("CASH_SESSION_REQUIRED"))
    );
    c.fund_safe(depot, "1000000").await?;
    let (_, admin_s) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(json!({"opening_float": "200"})),
        )
        .await?;
    let (st, _) = c
        .call(
            Method::POST,
            &cancel,
            &admin,
            Some(json!({"reason": "erreur"})),
        )
        .await?;
    assert_eq!(
        st,
        StatusCode::BAD_REQUEST,
        "200 en caisse < 1000 à rembourser"
    );
    let (_, s) = c
        .call(
            Method::POST,
            &format!("/cash-sessions/{}/movements", id_of(&admin_s)?),
            &admin,
            Some(json!({"kind": "cash_in", "amount": "1000", "reason": "appoint"})),
        )
        .await?;
    assert_eq!(cash(&s), "1200");

    // Annulation : remboursement des seules espèces (1000), la vente reste rattachée à la caisse d'origine.
    let (st, a) = c
        .call(
            Method::POST,
            &cancel,
            &admin,
            Some(json!({"reason": "erreur"})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{a}");
    let (_, s) = c
        .call(Method::GET, "/cash-sessions/current", &admin, None)
        .await?;
    assert_eq!(cash(&s), "200");
    let (_, mv) = c
        .call(
            Method::GET,
            &format!("/cash-sessions/{}/movements?limit=1", id_of(&s)?),
            &admin,
            None,
        )
        .await?;
    let last = mv["items"][0].clone();
    assert_eq!(
        (last["movement_type"].as_str(), last["amount"].as_str()),
        (Some("refund"), Some("-1000"))
    );
    let (_, s) = c
        .call(
            Method::GET,
            &format!("/cash-sessions/{}", id_of(&cs)?),
            &cashier,
            None,
        )
        .await?;
    assert_eq!(cash(&s), "1000", "la caisse du vendeur n'est pas modifiée");
    Ok(())
}

#[sqlx::test]
async fn session_visibility(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (depot, _) = setup(&c, &admin).await?;
    let mut tokens = Vec::new();
    for name in ["caisse1", "caisse2"] {
        let (id, t) = c.user(name, Role::Staff).await?;
        c.call(
            Method::PATCH,
            &format!("/users/{id}"),
            &admin,
            Some(json!({"depot_ids": [depot]})),
        )
        .await?;
        tokens.push(t);
    }
    c.fund_safe(depot, "1000000").await?;
    let url = format!("/depots/{depot}/cash-sessions");
    let (_, s1) = c
        .call(
            Method::POST,
            &url,
            &tokens[0],
            Some(json!({"opening_float": "100"})),
        )
        .await?;
    c.call(
        Method::POST,
        &url,
        &tokens[1],
        Some(json!({"opening_float": "100"})),
    )
    .await?;
    let s1 = id_of(&s1)?;

    // Un Staff ne voit ni ne clôture la session d'un autre (404) ; sa liste ne contient que la sienne.
    let (st, _) = c
        .call(
            Method::GET,
            &format!("/cash-sessions/{s1}"),
            &tokens[1],
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (st, _) = c
        .call(
            Method::POST,
            &format!("/cash-sessions/{s1}/close"),
            &tokens[1],
            Some(json!({"counted_cash": "100"})),
        )
        .await?;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (_, l) = c.call(Method::GET, &url, &tokens[1], None).await?;
    assert_eq!(l["items"].as_array().map(Vec::len), Some(1));

    // L'Admin voit tout et peut clôturer la session d'un caissier.
    let (_, l) = c
        .call(Method::GET, &format!("{url}?status=open"), &admin, None)
        .await?;
    assert_eq!(l["items"].as_array().map(Vec::len), Some(2));
    let (st, s) = c
        .call(
            Method::POST,
            &format!("/cash-sessions/{s1}/close"),
            &admin,
            Some(json!({"counted_cash": "100"})),
        )
        .await?;
    assert_eq!((st, s["difference"].as_str()), (StatusCode::OK, Some("0")));

    // Montants : chaînes uniquement.
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(json!({"opening_float": 100})),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    // Mouvements de caisse en ajout seul.
    assert!(
        sqlx::query("DELETE FROM cash_movements")
            .execute(&c.db)
            .await
            .is_err()
    );
    Ok(())
}
