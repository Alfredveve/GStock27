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
