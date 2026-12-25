//! Commissions vendeurs : taux historisés, relevés mensuels (marge × taux), versements en espèces.
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

#[sqlx::test]
async fn commission_rates(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (seller, seller_token) = c.user("vendeur", Role::Staff).await?;
    let (_, other) = c.user("autre", Role::Staff).await?;
    let url = format!("/users/{seller}/commission-rate");
    let list = format!("/users/{seller}/commission-rates");

    let (st, _) = c
        .call(Method::PUT, &url, &seller_token, Some(json!({"rate": "5"})))
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN, "taux fixé par l'Admin seulement");

    let (st, r) = c
        .call(Method::PUT, &url, &admin, Some(json!({"rate": "5"})))
        .await?;
    assert_eq!(st, StatusCode::OK, "{r}");
    let today: String = sqlx::query_scalar("SELECT (now() AT TIME ZONE 'UTC')::date::text")
        .fetch_one(&c.db)
        .await?;
    assert_eq!(
        (r["rate"].as_str(), r["effective_from"].as_str()),
        (Some("5"), Some(today.as_str()))
    );

    for bad in [
        json!({"rate": "100.5"}),
        json!({"rate": "1.12345"}),
        json!({"rate": "-1"}),
        json!({"rate": 5}),
    ] {
        let (st, _) = c.call(Method::PUT, &url, &admin, Some(bad.clone())).await?;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{bad}");
    }
    let last_month: String = sqlx::query_scalar(
        "SELECT ((date_trunc('month', now() AT TIME ZONE 'UTC') - interval '1 day')::date)::text",
    )
    .fetch_one(&c.db)
    .await?;
    let (st, _) = c
        .call(
            Method::PUT,
            &url,
            &admin,
            Some(json!({"rate": "6", "effective_from": last_month})),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "mois terminé : taux figé");

    // Même jour : remplace.
    let (st, _) = c
        .call(Method::PUT, &url, &admin, Some(json!({"rate": "7.5"})))
        .await?;
    assert_eq!(st, StatusCode::OK);
    let (st, rates) = c.call(Method::GET, &list, &seller_token, None).await?;
    assert_eq!(st, StatusCode::OK, "{rates}");
    assert_eq!(rates.as_array().map(Vec::len), Some(1));
    assert_eq!(rates[0]["rate"].as_str(), Some("7.5"));
    let (st, _) = c.call(Method::GET, &list, &other, None).await?;
    assert_eq!(st, StatusCode::FORBIDDEN);

    let actions = c.audit_actions().await?;
    assert_eq!(
        actions.iter().filter(|a| *a == "commission.rate").count(),
        2
    );
    Ok(())
}

/// Dépôt « D1 », produit à 1 000 (coût 600, 20 en stock), vendeur Staff du dépôt avec caisse,
/// caisse Admin (fond 5 000). Renvoie (dépôt, conditionnement, vendeur, jeton vendeur).
async fn shop(c: &Ctx, admin: &str) -> R<(Uuid, String, Uuid, String)> {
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
            Some(json!({"sku": "BRA", "name": "Bière",
                        "base_unit": {"name": "bouteille", "price_retail": "1000"}})),
        )
        .await?;
    let pk = p["packagings"][0]["id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let (st, r) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/stock/adjustments"),
            admin,
            Some(
                json!({"idempotency_key": "stock-init-01", "reason": "stock initial",
                        "lines": [{"packaging_id": pk, "quantity": 20, "unit_cost": "600"}]}),
            ),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{r}");
    let (seller, token) = c.user("vendeur", Role::Staff).await?;
    let (st, _) = c
        .call(
            Method::PATCH,
            &format!("/users/{seller}"),
            admin,
            Some(json!({"depot_ids": [depot]})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK);
    c.fund_safe(depot, "1000000").await?;
    for (t, float) in [(&token, "0"), (&admin.to_string(), "5000")] {
        let (st, s) = c
            .call(
                Method::POST,
                &format!("/depots/{depot}/cash-sessions"),
                t,
                Some(json!({"opening_float": float})),
            )
            .await?;
        assert_eq!(st, StatusCode::CREATED, "{s}");
    }
    Ok((depot, pk, seller, token))
}

/// Vente en espèces de `qty` bouteilles par le vendeur ; renvoie (vente, ligne).
async fn sell(
    c: &Ctx,
    token: &str,
    depot: Uuid,
    pk: &str,
    key: &str,
    qty: i64,
) -> R<(Uuid, String)> {
    let (st, s) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/sales"),
            token,
            Some(
                json!({"customer_id": common::WALK_IN, "idempotency_key": key, "lines": [{"packaging_id": pk, "quantity": qty}],
                        "payments": [{"method": "cash", "amount": format!("{}", qty * 1000)}]}),
            ),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{s}");
    Ok((
        id_of(&s)?,
        s["lines"][0]["id"].as_str().unwrap_or_default().to_string(),
    ))
}

/// 1er jour du mois `offset` (0 = courant, -1 = précédent) en UTC.
async fn month_first(c: &Ctx, offset: i32) -> R<String> {
    Ok(sqlx::query_scalar(
        "SELECT (date_trunc('month', now() AT TIME ZONE 'UTC') + make_interval(months => $1))::date::text",
    )
    .bind(offset)
    .fetch_one(&c.db)
    .await?)
}

/// Taux posé directement en base (dates passées interdites par l'API).
async fn rate_at(c: &Ctx, seller: Uuid, by: Uuid, rate: &str, from: &str) -> R {
    sqlx::query(
        "INSERT INTO seller_commission_rates (user_id, rate, effective_from, set_by) \
         VALUES ($1, $2::numeric, $3::date, $4)",
    )
    .bind(seller)
    .bind(rate)
    .bind(from)
    .bind(by)
    .execute(&c.db)
    .await?;
    Ok(())
}

async fn move_sale(c: &Ctx, sale: Uuid, at: &str) -> R {
    sqlx::query("UPDATE sales SET created_at = $2::timestamptz WHERE id = $1")
        .bind(sale)
        .bind(at)
        .execute(&c.db)
        .await?;
    Ok(())
}

/// Mois précédent : vente 1 (2 × 1 000, marge 800, taux 10 % → 80), vente 2 après passage du
/// taux à 20,125 % (marge 400 → 80,5), retour non remis en stock d'1 bouteille de la vente 1
/// (marge −1 000 au taux de la vente → −100). Commission 60,5 ; versable 60.
async fn last_month_activity(
    c: &Ctx,
    admin_id: Uuid,
    admin: &str,
) -> R<(Uuid, Uuid, String, String)> {
    let (depot, pk, seller, token) = shop(c, admin).await?;
    let m1 = month_first(c, -1).await?;
    rate_at(c, seller, admin_id, "10", "2000-01-01").await?;
    rate_at(c, seller, admin_id, "20.125", &m1).await?;
    sqlx::query(
        "UPDATE seller_commission_rates SET effective_from = $2::date + 14 \
         WHERE user_id = $1 AND rate = 20.125",
    )
    .bind(seller)
    .bind(&m1)
    .execute(&c.db)
    .await?;
    let (s1, line1) = sell(c, &token, depot, &pk, "vente-0001", 2).await?;
    let (s2, _) = sell(c, &token, depot, &pk, "vente-0002", 1).await?;
    move_sale(c, s1, &format!("{m1} 12:00:00+00")).await?;
    move_sale(c, s2, &format!("{m1} 12:00:00+00")).await?;
    sqlx::query("UPDATE sales SET created_at = created_at + interval '19 days' WHERE id = $1")
        .bind(s2)
        .execute(&c.db)
        .await?;
    let (st, r) = c
        .call(
            Method::POST,
            &format!("/sales/{s1}/returns"),
            admin,
            Some(
                json!({"idempotency_key": "retour-0001", "reason": "casse", "refund_method": "cash",
                        "lines": [{"sale_line_id": line1, "quantity": 1, "restock": false}]}),
            ),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{r}");
    sqlx::query("UPDATE sale_returns SET created_at = $2::timestamptz + interval '24 days' WHERE sale_id = $1")
        .bind(s1)
        .bind(format!("{m1} 12:00:00+00"))
        .execute(&c.db)
        .await?;
    Ok((depot, seller, token, m1[..7].to_string()))
}

#[sqlx::test]
async fn commission_statement(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (admin_id, admin) = c.user("admin", Role::Admin).await?;
    let (depot, seller, token, month) = last_month_activity(&c, admin_id, &admin).await?;
    let url = format!("/depots/{depot}/commissions/{seller}?month={month}");

    let (st, s) = c.call(Method::GET, &url, &token, None).await?;
    assert_eq!(st, StatusCode::OK, "{s}");
    let kinds: Vec<_> = s["events"]
        .as_array()
        .map(|v| {
            v.iter()
                .map(|e| (e["kind"].clone(), e["commission"].clone()))
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(
        kinds,
        vec![
            (json!("sale"), json!("80")),
            (json!("sale"), json!("80.5")),
            (json!("return"), json!("-100")),
        ]
    );
    assert_eq!(s["margin"], json!("200"));
    assert_eq!(s["commission"], json!("60.5"));
    assert_eq!(s["due"], json!("60.5"));
    assert_eq!(s["amount_payable"], json!("60"));
    assert_eq!(s["payable"], json!(true));
    assert_eq!(s["current_rate"], json!("20.125"));

    // Liste du mois : Admin oui, vendeur non.
    let list = format!("/depots/{depot}/commissions?month={month}");
    let (st, l) = c.call(Method::GET, &list, &admin, None).await?;
    assert_eq!(st, StatusCode::OK, "{l}");
    assert_eq!(l["items"].as_array().map(Vec::len), Some(1));
    assert_eq!(l["items"][0]["seller_name"], json!("vendeur"));
    let (st, _) = c.call(Method::GET, &list, &token, None).await?;
    assert_eq!(st, StatusCode::FORBIDDEN);

    // Relevé d'un autre : refusé au Staff.
    let (_, other) = c.user("autre", Role::Staff).await?;
    let (st, _) = c.call(Method::GET, &url, &other, None).await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, _) = c
        .call(
            Method::GET,
            &format!("/depots/{depot}/commissions/{seller}?month=2026-13"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    Ok(())
}

#[sqlx::test]
async fn commission_cancel_next_month(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (admin_id, admin) = c.user("admin", Role::Admin).await?;
    let (depot, pk, seller, token) = shop(&c, &admin).await?;
    rate_at(&c, seller, admin_id, "10", "2000-01-01").await?;
    let (sale, _) = sell(&c, &token, depot, &pk, "vente-0001", 1).await?;
    let (st, r) = c
        .call(
            Method::POST,
            &format!("/sales/{sale}/cancel"),
            &admin,
            Some(json!({"reason": "erreur"})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{r}");
    let (m2, m1) = (month_first(&c, -2).await?, month_first(&c, -1).await?);
    sqlx::query(
        "UPDATE sales SET created_at = $2::timestamptz, cancelled_at = $3::timestamptz WHERE id = $1",
    )
    .bind(sale)
    .bind(format!("{m2} 12:00:00+00"))
    .bind(format!("{m1} 12:00:00+00"))
    .execute(&c.db)
    .await?;

    let get = |m: String| format!("/depots/{depot}/commissions/{seller}?month={}", &m[..7]);
    let (_, a) = c.call(Method::GET, &get(m2), &admin, None).await?;
    assert_eq!(
        (a["commission"].clone(), a["due"].clone()),
        (json!("40"), json!("40"))
    );
    let (_, b) = c.call(Method::GET, &get(m1), &admin, None).await?;
    assert_eq!(
        (b["commission"].clone(), b["due"].clone()),
        (json!("-40"), json!("0"))
    );
    assert_eq!(b["events"][0]["kind"], json!("cancel"));
    assert_eq!(b["payable"], json!(false));
    Ok(())
}

#[sqlx::test]
async fn commission_payout(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (admin_id, admin) = c.user("admin", Role::Admin).await?;
    let (depot, seller, token, month) = last_month_activity(&c, admin_id, &admin).await?;
    let url = format!("/depots/{depot}/commissions/{seller}/payouts");
    let body = |key: &str, m: &str, amount: &str| json!({"idempotency_key": key, "month": m, "expected_amount": amount});
    let current = month_first(&c, 0).await?[..7].to_string();

    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &token,
            Some(body("versement-01", &month, "60")),
        )
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN, "vendeur");
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(body("versement-01", &current, "0")),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "mois en cours");
    let (_, admin2) = c.user("admin2", Role::Admin).await?;
    let (st, r) = c
        .call(
            Method::POST,
            &url,
            &admin2,
            Some(body("versement-01", &month, "60")),
        )
        .await?;
    assert_eq!(
        (st, r["error"]["code"].clone()),
        (StatusCode::BAD_REQUEST, json!("CASH_SESSION_REQUIRED"))
    );
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(body("versement-02", &month, "61")),
        )
        .await?;
    assert_eq!(st, StatusCode::CONFLICT, "montant affiché périmé");

    let cash_before = cash(&c, &admin).await?;
    let (st, p) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(body("versement-03", &month, "60")),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{p}");
    assert_eq!(p["payout"]["amount"], json!("60"));
    assert_eq!(p["payout"]["due_before"], json!("60.5"));
    assert_eq!(p["payable"], json!(false));
    let (st, again) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(body("versement-03", &month, "60")),
        )
        .await?;
    assert_eq!((st, &again), (StatusCode::OK, &p), "rejeu");
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(body("versement-04", &month, "60")),
        )
        .await?;
    assert_eq!(st, StatusCode::CONFLICT, "déjà versé");
    assert_eq!(
        cash(&c, &admin).await?,
        (cash_before.parse::<rust_decimal::Decimal>()? - rust_decimal::Decimal::from(60))
            .to_string()
    );
    let n: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM cash_movements WHERE movement_type = 'commission_payout'",
    )
    .fetch_one(&c.db)
    .await?;
    assert_eq!(n, 1);

    // Reliquat 0,5 reporté sur le mois en cours (aucune activité).
    let (_, s) = c
        .call(
            Method::GET,
            &format!("/depots/{depot}/commissions/{seller}?month={current}"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(
        (s["due"].clone(), s["payable"].clone()),
        (json!("0.5"), json!(false))
    );
    // Le mois versé reste consultable, versement joint, solde figé.
    let (_, s) = c
        .call(
            Method::GET,
            &format!("/depots/{depot}/commissions/{seller}?month={month}"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(
        (s["due"].clone(), s["payout"]["amount"].clone()),
        (json!("60.5"), json!("60"))
    );
    assert!(
        c.audit_actions()
            .await?
            .iter()
            .any(|a| a == "commission.payout")
    );
    let err = sqlx::query("DELETE FROM commission_payouts")
        .execute(&c.db)
        .await;
    assert!(err.is_err(), "versements immuables");
    Ok(())
}

async fn cash(c: &Ctx, token: &str) -> R<String> {
    let (_, s) = c
        .call(Method::GET, "/cash-sessions/current", token, None)
        .await?;
    Ok(s["current_cash"].as_str().unwrap_or_default().to_string())
}

/// Devise à 2 décimales : le versement prend les centimes (60,5 dû → 60,5 versé), alors qu'en
/// FCFA il est tronqué à l'unité (60).
#[sqlx::test]
async fn commission_payout_in_usd_pays_cents(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (admin_id, admin) = c.user("admin", Role::Admin).await?;
    let (depot, seller, _, month) = last_month_activity(&c, admin_id, &admin).await?;
    let (st, _) = c
        .call(
            Method::PUT,
            "/settings/currency",
            &admin,
            Some(json!({"code": "USD", "label": "$", "decimals": 2,
                        "denominations": ["100", "1", "0.01"]})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK);
    let (_, s) = c
        .call(
            Method::GET,
            &format!("/depots/{depot}/commissions/{seller}?month={month}"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(s["amount_payable"], json!("60.5"), "{s}");
    let (st, p) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/commissions/{seller}/payouts"),
            &admin,
            Some(json!({"idempotency_key": "versement-usd", "month": month, "expected_amount": "60.5"})),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{p}");
    assert_eq!(p["payout"]["amount"], json!("60.5"));
    assert_eq!(p["payout"]["due_before"], json!("60.5"));
    Ok(())
}
