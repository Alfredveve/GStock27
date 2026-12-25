//! Échéances clients : délai de paiement, imputation FIFO des règlements, relances idempotentes.
mod common;

use axum::http::{Method, StatusCode};
use chrono::{Duration, Utc};
use common::{Ctx, R, id_of};
use gstock27_backend::{models::user::Role, services::receivable_service, state::AppState};
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn overdue_follows_fifo_and_reminders_are_idempotent(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (admin_id, admin) = c.user("admin", Role::Admin).await?;
    let (_, staff) = c.user("staff", Role::Staff).await?;
    let (_, d) = c
        .call(
            Method::POST,
            "/depots",
            &admin,
            Some(json!({"code": "D1", "name": "Central"})),
        )
        .await?;
    let depot = id_of(&d)?;
    let (_, cu) = c
        .call(
            Method::POST,
            "/customers",
            &admin,
            Some(json!({"phone": "0600000000", "code": "C1", "name": "Bar du Port", "credit_limit": "10000"})),
        )
        .await?;
    let customer = id_of(&cu)?;
    let term_url = format!("/customers/{customer}/payment-term");

    // Délai : 10 jours. Staff interdit, valeur hors bornes refusée.
    let (st, _) = c
        .call(
            Method::PUT,
            &term_url,
            &staff,
            Some(json!({"payment_term_days": 10})),
        )
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, _) = c
        .call(
            Method::PUT,
            &term_url,
            &admin,
            Some(json!({"payment_term_days": 3651})),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    let (st, v) = c
        .call(
            Method::PUT,
            &term_url,
            &admin,
            Some(json!({"payment_term_days": 10})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["payment_term_days"], 10);

    // Dette de 1 300 datée de 60 jours (écriture directe : le grand livre est en ajout seul).
    sqlx::query(
        "INSERT INTO customer_ledger (customer_id, depot_id, entry_type, amount, user_id, created_at) \
         VALUES ($1, $2, 'sale_credit', 1300, $3, now() - interval '60 days')",
    )
    .bind(customer)
    .bind(depot)
    .bind(admin_id)
    .execute(&c.db)
    .await?;
    sqlx::query("UPDATE customers SET balance = balance + 1300 WHERE id = $1")
        .bind(customer)
        .execute(&c.db)
        .await?;

    // Règlement de 500 aujourd'hui : il solde la dette la plus ancienne (reste 800 échu).
    let (st, p) = c
        .call(
            Method::POST,
            &format!("/customers/{customer}/payments"),
            &admin,
            Some(
                json!({"idempotency_key": "reglement-0001", "depot_id": depot,
                        "method": "bank_transfer", "amount": "500"}),
            ),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{p}");

    // Vente à crédit du jour de 650 : pas encore échue.
    let (_, p) = c
        .call(
            Method::POST,
            "/products",
            &admin,
            Some(json!({"sku": "SOD", "name": "Soda",
                        "base_unit": {"name": "bouteille", "price_retail": "650"}})),
        )
        .await?;
    let pk = p["packagings"][0]["id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let (st, body) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/stock/adjustments"),
            &admin,
            Some(
                json!({"idempotency_key": "stock-init-soda", "reason": "init",
                        "lines": [{"packaging_id": pk, "quantity": 10, "unit_cost": "400"}]}),
            ),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{body}");
    let (st, body) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/sales"),
            &admin,
            Some(
                json!({"customer_id": customer, "idempotency_key": "vente-credit-01",
                        "lines": [{"packaging_id": pk, "quantity": 1}],
                        "payments": [{"method": "credit", "amount": "650"}]}),
            ),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{body}");

    // Liste des retards : 800 échus depuis le jour de la dette ancienne ; Staff refusé.
    let (st, list) = c
        .call(Method::GET, "/receivables/overdue", &admin, None)
        .await?;
    assert_eq!(st, StatusCode::OK, "{list}");
    assert_eq!(list["items"].as_array().map(Vec::len), Some(1), "{list}");
    assert_eq!(list["items"][0]["overdue_amount"], "800", "{list}");
    assert_eq!(list["items"][0]["payment_term_days"], 10);
    let oldest = (Utc::now() - Duration::days(60)).date_naive().to_string();
    assert_eq!(
        list["items"][0]["oldest_overdue_date"],
        oldest.as_str(),
        "{list}"
    );
    let (st, _) = c
        .call(Method::GET, "/receivables/overdue", &staff, None)
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);

    // Relance : une notification pour l'Admin, aucune nouvelle le même jour.
    let state = AppState {
        db: c.db.clone(),
        jwt: c.jwt.clone(),
        business_tz: "UTC".into(),
    };
    assert_eq!(receivable_service::remind_overdue(&state).await?, 1);
    assert_eq!(receivable_service::remind_overdue(&state).await?, 0);
    let (_, notes) = c.call(Method::GET, "/notifications", &admin, None).await?;
    let relance = notes["items"]
        .as_array()
        .and_then(|a| a.iter().find(|n| n["kind"] == "overdue_receivable"))
        .cloned()
        .unwrap_or_default();
    assert!(
        relance["message"]
            .as_str()
            .unwrap_or_default()
            .contains("Bar du Port"),
        "{notes}"
    );
    let (_, notes) = c.call(Method::GET, "/notifications", &staff, None).await?;
    assert_eq!(
        notes["unread_count"], 0,
        "relances réservées aux managers : {notes}"
    );

    // Délai retiré : plus de suivi d'échéance, plus de retard.
    let (st, v) = c
        .call(
            Method::PUT,
            &term_url,
            &admin,
            Some(json!({"payment_term_days": null})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert!(v["payment_term_days"].is_null());
    let (_, list) = c
        .call(Method::GET, "/receivables/overdue", &admin, None)
        .await?;
    assert_eq!(list["items"].as_array().map(Vec::len), Some(0), "{list}");
    Ok(())
}

#[sqlx::test]
async fn payment_term_is_readable_by_managers_only(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, staff) = c.user("staff", Role::Staff).await?;
    let (_, cu) = c
        .call(
            Method::POST,
            "/customers",
            &admin,
            Some(json!({"phone": "0600000001", "code": "C2", "name": "Café du Coin", "credit_limit": "0"})),
        )
        .await?;
    let customer = id_of(&cu)?;
    let term_url = format!("/customers/{customer}/payment-term");

    // Sans délai posé : null. Staff interdit en lecture comme en écriture.
    let (st, v) = c.call(Method::GET, &term_url, &admin, None).await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["payment_term_days"], json!(null));
    let (st, _) = c.call(Method::GET, &term_url, &staff, None).await?;
    assert_eq!(st, StatusCode::FORBIDDEN);

    let (st, _) = c
        .call(
            Method::PUT,
            &term_url,
            &admin,
            Some(json!({"payment_term_days": 15})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK);
    let (st, v) = c.call(Method::GET, &term_url, &admin, None).await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(v["payment_term_days"], json!(15));

    let (st, _) = c
        .call(
            Method::GET,
            "/customers/00000000-0000-0000-0000-000000000000/payment-term",
            &admin,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::NOT_FOUND);
    Ok(())
}
