//! Brouillard comptable : achats, règlements fournisseurs et clients, consignes, commissions.
mod accounting_common;
mod common;

use accounting_common::{entries_by_type, entry_lines, find_entry, journal, row, sell, shop};
use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

#[sqlx::test]
async fn purchase_with_cash_and_mobile_payment(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let sh = shop(&c, &admin).await?;
    // Espèces en caisse pour le règlement fournisseur.
    sell(
        &c,
        &admin,
        sh.depot,
        "vente-0001",
        None,
        &[(&sh.soda_pk, 4)],
        &[("cash", "2600")],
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
    let (s, p) = c
        .call(
            Method::POST,
            &format!("/depots/{}/purchases", sh.depot),
            &admin,
            Some(
                json!({"idempotency_key": "achat-000001", "supplier_id": supplier,
                        "supplier_reference": "FAC-9",
                        "lines": [{"packaging_id": sh.soda_pk, "quantity": 10, "unit_cost": "400"}],
                        "payments": [{"method": "cash", "amount": "1000"},
                                     {"method": "mobile_money", "amount": "500"}]}),
            ),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{p}");
    let id = id_of(&p)?.to_string();
    let number = p["number"].as_str().ok_or("numéro")?;
    let j = journal(&c, &admin, None).await?;
    assert_eq!(
        entry_lines(&j, "purchase", &id),
        vec![
            row("401", Some("F1"), "0", "4000"),
            row("601", None, "4000", "0")
        ]
    );
    let e = find_entry(&j, "purchase", &id).ok_or("achat")?;
    assert_eq!(
        (e["journal"].as_str(), e["piece"].as_str()),
        (Some("AC"), Some(number))
    );
    assert!(
        e["label"].as_str().is_some_and(|l| l.contains("FAC-9")),
        "{e}"
    );
    let mut pays = entries_by_type(&j, "supplier_payment");
    pays.sort();
    assert_eq!(
        pays,
        vec![
            (
                "CA".to_string(),
                number.to_string(),
                vec![
                    row("401", Some("F1"), "1000", "0"),
                    row("571101", None, "0", "1000")
                ]
            ),
            (
                "OD".to_string(),
                number.to_string(),
                vec![
                    row("401", Some("F1"), "500", "0"),
                    row("5851", None, "0", "500")
                ]
            ),
        ]
    );
    Ok(())
}

#[sqlx::test]
async fn customer_payment_cash(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let sh = shop(&c, &admin).await?;
    sell(
        &c,
        &admin,
        sh.depot,
        "vente-0001",
        Some(sh.customer),
        &[(&sh.soda_pk, 1)],
        &[("credit", "650")],
    )
    .await?;
    let (s, r) = c
        .call(
            Method::POST,
            &format!("/customers/{}/payments", sh.customer),
            &admin,
            Some(
                json!({"idempotency_key": "regl-0000001", "depot_id": sh.depot,
                        "method": "cash", "amount": "400"}),
            ),
        )
        .await?;
    assert!(s.is_success(), "{s} {r}");
    let j = journal(&c, &admin, None).await?;
    let pays = entries_by_type(&j, "customer_payment");
    assert_eq!(pays.len(), 1, "{j}");
    let (jn, piece, lines) = &pays[0];
    assert_eq!(jn, "CA");
    assert!(piece.starts_with("RGC-"), "{piece}");
    assert_eq!(
        lines,
        &vec![
            row("411", Some("C1"), "0", "400"),
            row("571101", None, "400", "0")
        ]
    );
    Ok(())
}

#[sqlx::test]
async fn deposit_refund_entry(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let sh = shop(&c, &admin).await?;
    // Espèces en caisse : 10 sodas = 6500.
    sell(
        &c,
        &admin,
        sh.depot,
        "vente-0001",
        None,
        &[(&sh.soda_pk, 10)],
        &[("cash", "6500")],
    )
    .await?;
    let (s, cas) = c
        .call(
            Method::POST,
            "/containers",
            &admin,
            Some(json!({"code": "CAS", "name": "Casier", "deposit_price": "3000"})),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{cas}");
    let (s, r) = c
        .call(
            Method::POST,
            &format!("/depots/{}/containers/movements", sh.depot),
            &admin,
            Some(
                json!({"idempotency_key": "remb-00000001", "movement_type": "deposit_refund",
                        "lines": [{"container_id": id_of(&cas)?, "quantity": 2}]}),
            ),
        )
        .await?;
    assert_eq!(s, StatusCode::OK, "{r}");
    let j = journal(&c, &admin, None).await?;
    let refunds = entries_by_type(&j, "deposit_refund");
    assert_eq!(refunds.len(), 1, "{j}");
    let (jn, piece, lines) = &refunds[0];
    assert_eq!(jn, "CA");
    assert!(piece.starts_with("CONS-"), "{piece}");
    assert_eq!(
        lines,
        &vec![
            row("4194", None, "6000", "0"),
            row("571101", None, "0", "6000")
        ]
    );
    Ok(())
}

// ─── Commission : scénario `last_month_activity` de tests/commissions.rs (copie locale) ──────

/// Dépôt « D1 », produit à 1 000 (coût 600, 20 en stock), vendeur Staff du dépôt avec caisse,
/// caisse Admin (fond 5 000). Renvoie (dépôt, conditionnement, vendeur, jeton vendeur).
async fn commission_shop(c: &Ctx, admin: &str) -> R<(Uuid, String, Uuid, String)> {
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

async fn sell_beer(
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

async fn month_first(c: &Ctx, offset: i32) -> R<String> {
    Ok(sqlx::query_scalar(
        "SELECT (date_trunc('month', now() AT TIME ZONE 'UTC') + make_interval(months => $1))::date::text",
    )
    .bind(offset)
    .fetch_one(&c.db)
    .await?)
}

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

/// Mois précédent : commission 60,5 ; versable 60.
async fn last_month_activity(c: &Ctx, admin_id: Uuid, admin: &str) -> R<(Uuid, Uuid, String)> {
    let (depot, pk, seller, token) = commission_shop(c, admin).await?;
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
    let (s1, line1) = sell_beer(c, &token, depot, &pk, "vente-0001", 2).await?;
    let (s2, _) = sell_beer(c, &token, depot, &pk, "vente-0002", 1).await?;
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
    Ok((depot, seller, m1[..7].to_string()))
}

#[sqlx::test]
async fn commission_payout_entry(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (admin_id, admin) = c.user("admin", Role::Admin).await?;
    let (depot, seller, month) = last_month_activity(&c, admin_id, &admin).await?;
    let (st, p) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/commissions/{seller}/payouts"),
            &admin,
            Some(
                json!({"idempotency_key": "versement-01", "month": month, "expected_amount": "60"}),
            ),
        )
        .await?;
    assert!(st.is_success(), "{st} {p}");
    // Journal du mois courant (date du versement), pas du mois de la commission.
    let j = journal(&c, &admin, None).await?;
    let payouts = entries_by_type(&j, "commission_payout");
    assert_eq!(payouts.len(), 1, "{j}");
    let (jn, piece, lines) = &payouts[0];
    assert_eq!(jn, "CA");
    assert_eq!(piece, &format!("COM-{month}-vendeur"));
    assert_eq!(
        lines,
        &vec![row("571101", None, "0", "60"), row("6612", None, "60", "0")]
    );
    let prev = journal(&c, &admin, Some(&month)).await?;
    assert!(entries_by_type(&prev, "commission_payout").is_empty());
    Ok(())
}
