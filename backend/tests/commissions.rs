//! Commissions vendeurs : taux historisés, relevés mensuels (marge × taux), versements en espèces.
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R};
use gstock27_backend::models::user::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn commission_rates(db: PgPool) -> R {
    let c = Ctx::new(db)?;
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
