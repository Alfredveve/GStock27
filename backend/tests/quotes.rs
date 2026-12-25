//! Devis : prix figés, transformation en vente aux prix garantis, expiration, annulation.
mod common;

use axum::http::{Method, StatusCode};
use chrono::{Duration, Utc};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

fn quote(key: &str, pk: &str, qty: i64, discount: Option<&str>) -> Value {
    let mut line = json!({"packaging_id": pk, "quantity": qty});
    if let Some(d) = discount {
        line["discount"] = json!(d);
    }
    json!({"idempotency_key": key, "lines": [line],
           "valid_until": (Utc::now() + Duration::days(7)).date_naive()})
}

#[sqlx::test]
async fn quote_prices_are_guaranteed_until_conversion(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (staff_id, staff) = c.user("vendeur", Role::Staff).await?;
    let (_, d) = c
        .call(
            Method::POST,
            "/depots",
            &admin,
            Some(json!({"code": "D1", "name": "Central"})),
        )
        .await?;
    let depot = id_of(&d)?;
    c.call(
        Method::PATCH,
        &format!("/users/{staff_id}"),
        &admin,
        Some(json!({"depot_ids": [depot]})),
    )
    .await?;
    let (_, p) = c
        .call(Method::POST, "/products", &admin, Some(json!({
            "sku": "SOD", "name": "Soda", "base_unit": {"name": "bouteille", "price_retail": "650"}
        })))
        .await?;
    let product = id_of(&p)?;
    let pk = p["packagings"][0]["id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    c.call(
        Method::POST,
        &format!("/depots/{depot}/stock/adjustments"),
        &admin,
        Some(json!({"idempotency_key": "stock-init-01", "reason": "init",
                    "lines": [{"packaging_id": pk, "quantity": 100, "unit_cost": "400"}]})),
    )
    .await?;
    let quotes = format!("/depots/{depot}/quotes");

    // Remise réservée aux Admin/Superuser ; validité bornée.
    let (st, _) = c
        .call(
            Method::POST,
            &quotes,
            &staff,
            Some(quote("devis-000001", &pk, 10, Some("100"))),
        )
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let mut past = quote("devis-000002", &pk, 1, None);
    past["valid_until"] = json!((Utc::now() - Duration::days(2)).date_naive());
    let (st, _) = c.call(Method::POST, &quotes, &staff, Some(past)).await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "validité passée");

    let body = quote("devis-000003", &pk, 10, None);
    let (st, q1) = c
        .call(Method::POST, &quotes, &staff, Some(body.clone()))
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{q1}");
    assert_eq!(
        q1["number"].as_str().map(String::from),
        Some(format!("D1-D{}-000001", Utc::now().format("%Y")))
    );
    assert_eq!(
        (q1["status"].as_str(), q1["total"].as_str()),
        (Some("open"), Some("6500"))
    );
    assert_eq!(q1["lines"][0]["product_name"].as_str(), Some("Soda"));
    let (st, again) = c.call(Method::POST, &quotes, &staff, Some(body)).await?;
    assert_eq!(
        (st, &again["id"]),
        (StatusCode::OK, &q1["id"]),
        "rejeu idempotent"
    );
    let (_, l) = c
        .call(Method::GET, &format!("/depots/{depot}/stock"), &admin, None)
        .await?;
    assert_eq!(
        l["items"][0]["quantity_base"].as_i64(),
        Some(100),
        "devis sans effet sur le stock"
    );

    // Hausse du catalogue après le devis : la vente reprend le prix garanti.
    let (st, _) = c
        .call(
            Method::PATCH,
            &format!("/products/{product}/packagings/{pk}"),
            &admin,
            Some(json!({"price_retail": "700"})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK);
    let id1 = id_of(&q1)?;
    let convert = format!("/quotes/{id1}/convert");
    let pay = |key: &str| json!({"customer_id": common::WALK_IN, "idempotency_key": key, "payments": [{"method": "cash", "amount": "7000"}]});
    // Pas de conversion sans client, même avec paiement comptant.
    let (st, e) = c
        .call(
            Method::POST,
            &convert,
            &staff,
            Some(json!({"idempotency_key": "conv-sans-client", "payments": [{"method": "cash", "amount": "7000"}]})),
        )
        .await?;
    assert_eq!(
        (st, e["error"]["code"].as_str()),
        (StatusCode::BAD_REQUEST, Some("CUSTOMER_REQUIRED"))
    );
    let (st, e) = c
        .call(Method::POST, &convert, &staff, Some(pay("conv-000001")))
        .await?;
    assert_eq!(
        st,
        StatusCode::BAD_REQUEST,
        "session de caisse requise : {e}"
    );
    c.call(
        Method::POST,
        &format!("/depots/{depot}/cash-sessions"),
        &staff,
        Some(json!({"opening_float": "0"})),
    )
    .await?;
    let (st, sale) = c
        .call(Method::POST, &convert, &staff, Some(pay("conv-000002")))
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{sale}");
    assert_eq!(
        (
            sale["total"].as_str(),
            sale["change_due"].as_str(),
            sale["lines"][0]["unit_price"].as_str()
        ),
        (Some("6500"), Some("500"), Some("650")),
        "prix du devis garanti"
    );
    let (st, again) = c
        .call(Method::POST, &convert, &staff, Some(pay("conv-000002")))
        .await?;
    assert_eq!(
        (st, &again["id"]),
        (StatusCode::OK, &sale["id"]),
        "rejeu idempotent"
    );
    let (st, _) = c
        .call(Method::POST, &convert, &staff, Some(pay("conv-000003")))
        .await?;
    assert_eq!(st, StatusCode::CONFLICT, "déjà transformé");
    let (_, q) = c
        .call(Method::GET, &format!("/quotes/{id1}"), &staff, None)
        .await?;
    assert_eq!(
        (q["status"].as_str(), q["sale_number"].as_str()),
        (Some("converted"), sale["number"].as_str())
    );
    let (_, l) = c
        .call(Method::GET, &format!("/depots/{depot}/stock"), &admin, None)
        .await?;
    assert_eq!(l["items"][0]["quantity_base"].as_i64(), Some(90));

    // Devis remisé (admin) puis expiré : transformation refusée.
    let (st, q2) = c
        .call(
            Method::POST,
            &quotes,
            &admin,
            Some(quote("devis-000004", &pk, 2, Some("100"))),
        )
        .await?;
    assert_eq!(
        (st, q2["total"].as_str()),
        (StatusCode::CREATED, Some("1300")),
        "{q2}"
    );
    let id2 = id_of(&q2)?;
    sqlx::query("UPDATE quotes SET valid_until = CURRENT_DATE - 1 WHERE id = $1")
        .bind(id2)
        .execute(&c.db)
        .await?;
    let (st, _) = c
        .call(
            Method::POST,
            &format!("/quotes/{id2}/convert"),
            &staff,
            Some(pay("conv-000004")),
        )
        .await?;
    assert_eq!(st, StatusCode::CONFLICT, "expiré");
    let (_, list) = c
        .call(
            Method::GET,
            &format!("{quotes}?status=expired"),
            &staff,
            None,
        )
        .await?;
    assert_eq!(list["items"].as_array().map(Vec::len), Some(1));

    // Annulation : auteur ou Admin/Superuser, motif, auditée.
    let cancel = format!("/quotes/{id2}/cancel");
    let (st, _) = c
        .call(Method::POST, &cancel, &staff, Some(json!({"reason": "x"})))
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN, "devis d'un autre");
    let (st, _) = c
        .call(Method::POST, &cancel, &admin, Some(json!({"reason": " "})))
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    let (st, q) = c
        .call(
            Method::POST,
            &cancel,
            &admin,
            Some(json!({"reason": "client parti"})),
        )
        .await?;
    assert_eq!(
        (st, q["status"].as_str()),
        (StatusCode::OK, Some("cancelled"))
    );
    let (st, _) = c
        .call(
            Method::POST,
            &cancel,
            &admin,
            Some(json!({"reason": "encore"})),
        )
        .await?;
    assert_eq!(st, StatusCode::CONFLICT);
    let (_, a) = c
        .call(Method::GET, "/audit-logs?action=quote.cancel", &admin, None)
        .await?;
    assert_eq!(a["items"].as_array().map(Vec::len), Some(1));
    let (_, list) = c
        .call(Method::GET, &format!("{quotes}?status=open"), &staff, None)
        .await?;
    assert_eq!(list["items"].as_array().map(Vec::len), Some(0));
    Ok(())
}
