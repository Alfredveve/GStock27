//! Devise de l'installation (`GET`/`PUT /settings/currency`) : valeur initiale FCFA, Admin seul,
//! validation, audit.
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R};
use gstock27_backend::models::user::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

fn gnf() -> Value {
    json!({
        "code": "GNF", "label": "GNF", "decimals": 0,
        "denominations": ["20000", "10000", "5000", "2000", "1000", "500", "100", "50", "25", "10", "5", "1"]
    })
}

#[sqlx::test]
async fn get_currency_defaults_to_fcfa(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, staff) = c.user("vendeur", Role::Staff).await?;
    let (s, v) = c
        .call(Method::GET, "/settings/currency", &staff, None)
        .await?;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["code"], "XOF");
    assert_eq!(v["label"], "FCFA");
    assert_eq!(v["decimals"], 0);
    let d = v["denominations"].as_array().ok_or("coupures")?;
    assert_eq!(d.len(), 12);
    assert_eq!(d[0], "10000");
    assert_eq!(d[11], "5");
    Ok(())
}

#[sqlx::test]
async fn admin_sets_currency_and_it_is_audited(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (s, v) = c
        .call(Method::PUT, "/settings/currency", &admin, Some(gnf()))
        .await?;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (_, v) = c
        .call(Method::GET, "/settings/currency", &admin, None)
        .await?;
    assert_eq!(v["code"], "GNF");
    assert_eq!(v["denominations"][0], "20000");
    assert_eq!(v["denominations"][11], "1");
    assert!(
        c.audit_actions()
            .await?
            .iter()
            .any(|a| a == "settings.currency")
    );
    Ok(())
}

#[sqlx::test]
async fn put_currency_requires_admin(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, sup) = c.user("chef", Role::Superuser).await?;
    let (_, staff) = c.user("vendeur", Role::Staff).await?;
    for t in [&sup, &staff] {
        let (s, _) = c
            .call(Method::PUT, "/settings/currency", t, Some(gnf()))
            .await?;
        assert_eq!(s, StatusCode::FORBIDDEN);
    }
    Ok(())
}

#[sqlx::test]
async fn put_currency_rejects_bad_denominations(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let with = |k: &str, val: Value| {
        let mut b = gnf();
        b[k] = val;
        b
    };
    let bad = [
        with("denominations", json!(["500", "1000"])),
        with("denominations", json!(["1000", "1000"])),
        with("denominations", json!(["0"])),
        with("denominations", json!(["0.5"])),
        with("denominations", json!([])),
        with("denominations", json!(["-5"])),
        with("code", json!("gn")),
        with("label", json!("  ")),
        with("label", json!("123456789")),
        with("decimals", json!(5)),
    ];
    for body in bad {
        let (s, v) = c
            .call(
                Method::PUT,
                "/settings/currency",
                &admin,
                Some(body.clone()),
            )
            .await?;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{body} → {v}");
    }
    let (_, v) = c
        .call(Method::GET, "/settings/currency", &admin, None)
        .await?;
    assert_eq!(v["code"], "XOF");
    Ok(())
}
