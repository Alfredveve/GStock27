//! Dépenses : catégories, paiement depuis le coffre (ou la banque), annulation, synthèse.
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

async fn safe_balance(c: &Ctx, admin: &str, depot: Uuid) -> R<Value> {
    let (_, a) = c
        .call(Method::GET, "/treasury/accounts", admin, None)
        .await?;
    Ok(a.as_array()
        .and_then(|v| v.iter().find(|x| x["depot_id"] == json!(depot)))
        .map(|x| x["balance"].clone())
        .unwrap_or(Value::Null))
}

fn category(cats: &Value, name: &str) -> String {
    cats.as_array()
        .and_then(|v| v.iter().find(|c| c["name"] == name))
        .and_then(|c| c["id"].as_str())
        .unwrap_or_default()
        .to_string()
}

fn expense(key: &str, cat: &str, amount: &str) -> Value {
    json!({"idempotency_key": key, "category_id": cat, "amount": amount,
           "payee": "Station Total", "reason": "plein camion", "receipt_ref": "T-881"})
}

#[sqlx::test]
async fn expenses_flow(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, staff) = c.user("vendeur", Role::Staff).await?;
    let (_, d) = c
        .call(
            Method::POST,
            "/depots",
            &admin,
            Some(json!({"code": "D1", "name": "Central"})),
        )
        .await?;
    let depot = id_of(&d)?;
    c.fund_safe(depot, "50000").await?;

    let (st, cats) = c
        .call(Method::GET, "/expense-categories", &admin, None)
        .await?;
    assert_eq!(st, StatusCode::OK, "{cats}");
    assert_eq!(cats.as_array().map(Vec::len), Some(9));
    let fuel = category(&cats, "Carburant");
    let rent = category(&cats, "Loyer");
    let url = format!("/depots/{depot}/expenses");

    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &staff,
            Some(expense("depense-0001", &fuel, "12500")),
        )
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);

    let (st, e) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(expense("depense-0001", &fuel, "12500")),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{e}");
    let year: String = sqlx::query_scalar("SELECT extract(year FROM now())::int::text")
        .fetch_one(&c.db)
        .await?;
    assert_eq!(e["number"], json!(format!("D1-DE{year}-000001")));
    assert_eq!(
        (e["category_name"].clone(), e["account_name"].clone()),
        (json!("Carburant"), json!("Coffre D1"))
    );
    assert_eq!(safe_balance(&c, &admin, depot).await?, json!("37500"));
    let (st, again) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(expense("depense-0001", &fuel, "12500")),
        )
        .await?;
    assert_eq!((st, &again), (StatusCode::OK, &e), "rejeu");

    let (st, err) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(expense("depense-0002", &fuel, "40000")),
        )
        .await?;
    assert_eq!(
        (st, err["error"]["code"].as_str()),
        (StatusCode::BAD_REQUEST, Some("SAFE_INSUFFICIENT"))
    );

    let id = id_of(&e)?;
    let cancel = format!("/expenses/{id}/cancel");
    let (st, x) = c
        .call(
            Method::POST,
            &cancel,
            &admin,
            Some(json!({"reason": "doublon"})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{x}");
    assert_eq!(
        (x["status"].clone(), x["cancelled_by_name"].clone()),
        (json!("cancelled"), json!("admin"))
    );
    assert_eq!(safe_balance(&c, &admin, depot).await?, json!("50000"));
    let (st, _) = c
        .call(
            Method::POST,
            &cancel,
            &admin,
            Some(json!({"reason": "encore"})),
        )
        .await?;
    assert_eq!(st, StatusCode::CONFLICT);

    let summary = format!("/depots/{depot}/expenses/summary");
    let (_, s) = c.call(Method::GET, &summary, &admin, None).await?;
    assert_eq!(s["categories"], json!([]));
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(expense("depense-0003", &rent, "10000")),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED);
    let (_, s) = c.call(Method::GET, &summary, &admin, None).await?;
    assert_eq!(
        (
            s["categories"][0]["category_name"].clone(),
            s["categories"][0]["count"].clone(),
            s["categories"][0]["total"].clone(),
            s["total"].clone()
        ),
        (json!("Loyer"), json!(1), json!("10000"), json!("10000"))
    );

    let (_, l) = c
        .call(
            Method::GET,
            &format!("{url}?status=cancelled"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(l["items"].as_array().map(Vec::len), Some(1));

    // Catégorie désactivée : refusée.
    let (st, _) = c
        .call(
            Method::PATCH,
            &format!("/expense-categories/{rent}"),
            &admin,
            Some(json!({"is_active": false})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK);
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(expense("depense-0004", &rent, "100")),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);

    let actions = c.audit_actions().await?;
    assert!(actions.iter().any(|a| a == "expense.create"));
    assert!(actions.iter().any(|a| a == "expense.cancel"));
    Ok(())
}
