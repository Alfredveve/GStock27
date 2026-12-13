//! Trésorerie : coffres par dépôt, comptes bancaires, registre en ajout seul, caisse ↔ coffre,
//! versements.
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

async fn depot(c: &Ctx, admin: &str, code: &str) -> R<Uuid> {
    let (st, d) = c
        .call(
            Method::POST,
            "/depots",
            admin,
            Some(json!({"code": code, "name": code})),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{d}");
    id_of(&d)
}

async fn accounts(c: &Ctx, token: &str) -> R<Vec<Value>> {
    let (st, a) = c
        .call(Method::GET, "/treasury/accounts", token, None)
        .await?;
    assert_eq!(st, StatusCode::OK, "{a}");
    Ok(a.as_array().cloned().unwrap_or_default())
}

async fn safe_of(c: &Ctx, admin: &str, depot: Uuid) -> R<Value> {
    accounts(c, admin)
        .await?
        .into_iter()
        .find(|a| a["kind"] == "safe" && a["depot_id"] == json!(depot))
        .ok_or_else(|| "coffre introuvable".into())
}

async fn bal(c: &Ctx, admin: &str, depot: Uuid) -> R<Value> {
    Ok(safe_of(c, admin, depot).await?["balance"].clone())
}

fn entry(key: &str, kind: &str, amount: &str, reason: &str) -> Value {
    json!({"idempotency_key": key, "kind": kind, "amount": amount, "reason": reason})
}

fn code(v: &Value) -> Option<&str> {
    v["error"]["code"].as_str()
}

#[sqlx::test]
async fn treasury_accounts(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, staff) = c.user("vendeur", Role::Staff).await?;
    let (_, sup) = c.user("chef", Role::Superuser).await?;
    let d1 = depot(&c, &admin, "D1").await?;

    let safe = safe_of(&c, &admin, d1).await?;
    assert_eq!(
        (safe["balance"].as_str(), safe["depot_code"].as_str()),
        (Some("0"), Some("D1"))
    );
    let safe_id = id_of(&safe)?;

    let (st, bank) = c
        .call(
            Method::POST,
            "/treasury/accounts",
            &admin,
            Some(
                json!({"name": "Compte courant", "bank_name": "BICIGUI", "account_number": "0012"}),
            ),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{bank}");
    assert_eq!(
        (bank["kind"].as_str(), bank["balance"].as_str()),
        (Some("bank"), Some("0"))
    );
    let bank_id = id_of(&bank)?;

    let url = format!("/treasury/accounts/{safe_id}/entries");
    let body = entry("ajust-000001", "adjustment", "150000", "Solde initial");
    let (st, a) = c
        .call(Method::POST, &url, &admin, Some(body.clone()))
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{a}");
    assert_eq!(a["balance"], json!("150000"));
    let (st, again) = c.call(Method::POST, &url, &admin, Some(body)).await?;
    assert_eq!((st, &again), (StatusCode::OK, &a), "rejeu");

    let (st, e) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(entry("ajust-000002", "adjustment", "-200000", "écart")),
        )
        .await?;
    assert_eq!(
        (st, code(&e)),
        (StatusCode::BAD_REQUEST, Some("SAFE_INSUFFICIENT"))
    );
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(entry("ajust-000003", "adjustment", "100", "")),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "motif requis");
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(entry("ajust-000004", "bank_in", "100", "x")),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "bank_in sur un coffre");
    let (st, _) = c
        .call(
            Method::POST,
            &format!("/treasury/accounts/{bank_id}/entries"),
            &admin,
            Some(entry("banque-00001", "bank_out", "100", "frais")),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "banque à 0");
    let (st, b) = c
        .call(
            Method::POST,
            &format!("/treasury/accounts/{bank_id}/entries"),
            &admin,
            Some(entry("banque-00002", "bank_in", "2500", "virement client")),
        )
        .await?;
    assert_eq!(
        (st, b["balance"].clone()),
        (StatusCode::CREATED, json!("2500"))
    );

    let mv = format!("/treasury/accounts/{safe_id}/movements");
    let (st, m) = c.call(Method::GET, &mv, &admin, None).await?;
    assert_eq!(st, StatusCode::OK, "{m}");
    assert_eq!(m["items"].as_array().map(Vec::len), Some(1));
    assert_eq!(
        (
            m["items"][0]["movement_type"].clone(),
            m["items"][0]["balance_after"].clone(),
            m["items"][0]["user_name"].clone()
        ),
        (json!("adjustment"), json!("150000"), json!("admin"))
    );

    // Droits.
    let (st, _) = c
        .call(Method::GET, "/treasury/accounts", &staff, None)
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    assert!(
        accounts(&c, &sup)
            .await?
            .iter()
            .all(|a| a["kind"] == "bank")
    );
    let (st, _) = c.call(Method::GET, &mv, &sup, None).await?;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &sup,
            Some(entry("ajust-000005", "adjustment", "1", "x")),
        )
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN, "ajustement Admin seulement");

    // Désactivation d'un compte non vide refusée.
    let (st, _) = c
        .call(
            Method::PATCH,
            &format!("/treasury/accounts/{bank_id}"),
            &admin,
            Some(json!({"is_active": false})),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);

    let actions = c.audit_actions().await?;
    assert!(actions.iter().any(|a| a == "treasury.adjust"));
    assert!(actions.iter().any(|a| a == "treasury.bank_entry"));
    assert!(
        sqlx::query("DELETE FROM treasury_movements")
            .execute(&c.db)
            .await
            .is_err()
    );
    Ok(())
}

#[sqlx::test]
async fn treasury_cash_flow(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let d1 = depot(&c, &admin, "D1").await?;
    c.fund_safe(d1, "10000").await?;
    let open = format!("/depots/{d1}/cash-sessions");

    let (st, e) = c
        .call(
            Method::POST,
            &open,
            &admin,
            Some(json!({"opening_float": "12000"})),
        )
        .await?;
    assert_eq!(
        (st, code(&e)),
        (StatusCode::BAD_REQUEST, Some("SAFE_INSUFFICIENT"))
    );
    let (st, _) = c
        .call(Method::GET, "/cash-sessions/current", &admin, None)
        .await?;
    assert_eq!(st, StatusCode::NOT_FOUND, "aucune session créée");

    let (st, s) = c
        .call(
            Method::POST,
            &open,
            &admin,
            Some(json!({"opening_float": "3000"})),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{s}");
    assert_eq!(bal(&c, &admin, d1).await?, json!("7000"));
    let sid = s["id"].as_str().unwrap_or_default().to_string();
    let mv = format!("/cash-sessions/{sid}/movements");
    let manual =
        |kind: &str, amount: &str| json!({"kind": kind, "amount": amount, "reason": "appoint"});

    let (st, _) = c
        .call(Method::POST, &mv, &admin, Some(manual("cash_in", "1000")))
        .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(bal(&c, &admin, d1).await?, json!("6000"));
    let (st, e) = c
        .call(Method::POST, &mv, &admin, Some(manual("cash_in", "7000")))
        .await?;
    assert_eq!(
        (st, code(&e)),
        (StatusCode::BAD_REQUEST, Some("SAFE_INSUFFICIENT"))
    );
    let (st, _) = c
        .call(Method::POST, &mv, &admin, Some(manual("cash_out", "500")))
        .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(bal(&c, &admin, d1).await?, json!("6500"));

    // Attendu 3 500, compté 3 400 : le coffre reçoit le compté.
    let (st, r) = c
        .call(
            Method::POST,
            &format!("/cash-sessions/{sid}/close"),
            &admin,
            Some(json!({"counted_cash": "3400", "note": "écart"})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{r}");
    assert_eq!(bal(&c, &admin, d1).await?, json!("9900"));

    // Coffre vidé : fond 0 toujours possible.
    let id = id_of(&safe_of(&c, &admin, d1).await?)?;
    let (st, _) = c
        .call(
            Method::POST,
            &format!("/treasury/accounts/{id}/entries"),
            &admin,
            Some(entry("ajust-vider-1", "adjustment", "-9900", "test")),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED);
    let (st, _) = c
        .call(
            Method::POST,
            &open,
            &admin,
            Some(json!({"opening_float": "0"})),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED);
    let (_, m) = c
        .call(
            Method::GET,
            &format!("/treasury/accounts/{id}/movements"),
            &admin,
            None,
        )
        .await?;
    let kinds: Vec<_> = m["items"]
        .as_array()
        .map(|v| v.iter().map(|x| x["movement_type"].clone()).collect())
        .unwrap_or_default();
    assert_eq!(
        kinds,
        vec![
            json!("adjustment"),
            json!("session_close"),
            json!("cash_out"),
            json!("cash_in"),
            json!("session_open"),
            json!("adjustment")
        ]
    );
    Ok(())
}

/// Excédent déclaré à la clôture : le coffre ne reçoit que l'attendu, l'écart reste sur la caisse.
#[sqlx::test]
async fn treasury_close_surplus_not_credited(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let d1 = depot(&c, &admin, "D1").await?;
    c.fund_safe(d1, "10000").await?;
    let (st, s) = c
        .call(
            Method::POST,
            &format!("/depots/{d1}/cash-sessions"),
            &admin,
            Some(json!({"opening_float": "2000"})),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{s}");
    assert_eq!(bal(&c, &admin, d1).await?, json!("8000"));
    let sid = s["id"].as_str().unwrap_or_default().to_string();

    // Attendu 2 000, déclaré 9 999 999 : le coffre ne reçoit que 2 000.
    let (st, r) = c
        .call(
            Method::POST,
            &format!("/cash-sessions/{sid}/close"),
            &admin,
            Some(json!({"counted_cash": "9999999", "note": "excédent"})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{r}");
    assert_eq!(bal(&c, &admin, d1).await?, json!("10000"));
    assert_eq!(r["difference"], json!("9997999"), "{r}");
    Ok(())
}

#[sqlx::test]
async fn treasury_transfers(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, staff) = c.user("vendeur", Role::Staff).await?;
    let d1 = depot(&c, &admin, "D1").await?;
    let d2 = depot(&c, &admin, "D2").await?;
    c.fund_safe(d1, "100000").await?;
    let safe = id_of(&safe_of(&c, &admin, d1).await?)?;
    let safe2 = id_of(&safe_of(&c, &admin, d2).await?)?;
    let bank = |name: &str| json!({"name": name});
    let (_, b) = c
        .call(
            Method::POST,
            "/treasury/accounts",
            &admin,
            Some(bank("Banque")),
        )
        .await?;
    let bank_id = id_of(&b)?;
    let (_, b2) = c
        .call(
            Method::POST,
            "/treasury/accounts",
            &admin,
            Some(bank("Ancienne")),
        )
        .await?;
    let old_bank = id_of(&b2)?;
    let (st, _) = c
        .call(
            Method::PATCH,
            &format!("/treasury/accounts/{old_bank}"),
            &admin,
            Some(json!({"is_active": false})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK);

    let t = |key: &str, from: Uuid, to: Uuid, amount: &str| {
        json!({"idempotency_key": key, "from_account_id": from, "to_account_id": to,
               "amount": amount, "reference": "BRD-12"})
    };
    let url = "/treasury/transfers";
    let body = t("versement-01", safe, bank_id, "80000");
    let (st, r) = c
        .call(Method::POST, url, &admin, Some(body.clone()))
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{r}");
    assert_eq!(
        (r["from"]["balance"].clone(), r["to"]["balance"].clone()),
        (json!("20000"), json!("80000"))
    );
    let (st, again) = c.call(Method::POST, url, &admin, Some(body)).await?;
    assert_eq!((st, &again), (StatusCode::OK, &r), "rejeu");
    let n: i64 =
        sqlx::query_scalar("SELECT count(*) FROM treasury_movements WHERE transfer_id = $1::uuid")
            .bind(r["transfer_id"].as_str().unwrap_or_default())
            .fetch_one(&c.db)
            .await?;
    assert_eq!(n, 2);

    let (st, e) = c
        .call(
            Method::POST,
            url,
            &admin,
            Some(t("versement-02", safe, bank_id, "30000")),
        )
        .await?;
    assert_eq!(
        (st, code(&e)),
        (StatusCode::BAD_REQUEST, Some("SAFE_INSUFFICIENT"))
    );
    let (st, r) = c
        .call(
            Method::POST,
            url,
            &admin,
            Some(t("versement-03", bank_id, safe, "5000")),
        )
        .await?;
    assert_eq!(
        (st, r["to"]["balance"].clone()),
        (StatusCode::CREATED, json!("25000"))
    );
    for (key, from, to) in [
        ("versement-04", safe, safe),
        ("versement-05", safe, old_bank),
        ("versement-06", safe, safe2),
    ] {
        let (st, _) = c
            .call(Method::POST, url, &admin, Some(t(key, from, to, "1")))
            .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{key}");
    }
    let (st, _) = c
        .call(
            Method::POST,
            url,
            &staff,
            Some(t("versement-07", safe, bank_id, "1")),
        )
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    assert!(
        c.audit_actions()
            .await?
            .iter()
            .any(|a| a == "treasury.transfer")
    );
    Ok(())
}

#[sqlx::test]
async fn opening_entry_sets_balance(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let d = depot(&c, &admin, "D1").await?;
    let safe_id = id_of(&safe_of(&c, &admin, d).await?)?;
    let url = format!("/treasury/accounts/{safe_id}/entries");
    // Motif facultatif pour une reprise.
    let body = json!({"idempotency_key": "opening-0001", "kind": "opening", "amount": "250000"});
    let (st, a) = c
        .call(Method::POST, &url, &admin, Some(body.clone()))
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{a}");
    assert_eq!(a["balance"], json!("250000"));
    let (st, again) = c.call(Method::POST, &url, &admin, Some(body)).await?;
    assert_eq!((st, &again), (StatusCode::OK, &a), "rejeu");
    let kind: String =
        sqlx::query_scalar("SELECT movement_type FROM treasury_movements WHERE account_id = $1")
            .bind(safe_id)
            .fetch_one(&c.db)
            .await?;
    assert_eq!(kind, "opening");
    assert!(
        c.audit_actions()
            .await?
            .contains(&"treasury.opening".to_string())
    );
    // Montant > 0 uniquement.
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(json!({"idempotency_key": "opening-0002", "kind": "opening", "amount": "-5"})),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    // Motif toujours requis pour les autres opérations.
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(json!({"idempotency_key": "ajust-0003", "kind": "adjustment", "amount": "5"})),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    Ok(())
}

#[sqlx::test]
async fn opening_refused_after_movement(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let d = depot(&c, &admin, "D1").await?;
    let safe_id = id_of(&safe_of(&c, &admin, d).await?)?;
    let url = format!("/treasury/accounts/{safe_id}/entries");
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(entry("ajust-000001", "adjustment", "10", "écart")),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED);
    let (st, v) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(json!({"idempotency_key": "opening-0001", "kind": "opening", "amount": "250000"})),
        )
        .await?;
    assert_eq!(st, StatusCode::CONFLICT, "{v}");
    assert_eq!(code(&v), Some("OPENING_ALREADY_SET"));
    assert_eq!(bal(&c, &admin, d).await?, json!("10"));
    Ok(())
}

#[sqlx::test]
async fn opening_admin_only(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, sup) = c.user("sup", Role::Superuser).await?;
    let d = depot(&c, &admin, "D1").await?;
    let safe_id = id_of(&safe_of(&c, &admin, d).await?)?;
    let (st, _) = c
        .call(
            Method::POST,
            &format!("/treasury/accounts/{safe_id}/entries"),
            &sup,
            Some(json!({"idempotency_key": "opening-0001", "kind": "opening", "amount": "1"})),
        )
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    Ok(())
}
