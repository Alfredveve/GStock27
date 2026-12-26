//! Notifications persistantes : alerte « stock faible » au franchissement du seuil, destinataires
//! (Admin et utilisateurs du dépôt), lecture et marquage limités à l'utilisateur connecté.
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::json;
use sqlx::PgPool;

async fn sell(
    c: &Ctx,
    admin: &str,
    depot: uuid::Uuid,
    pk: &str,
    key: &str,
    qty: i64,
) -> R<(StatusCode, serde_json::Value)> {
    c.call(
        Method::POST,
        &format!("/depots/{depot}/sales"),
        admin,
        Some(json!({
            "customer_id": common::WALK_IN,
            "idempotency_key": key,
            "lines": [{"packaging_id": pk, "quantity": qty}],
            "payments": [{"method": "card", "amount": (650 * qty).to_string()}]
        })),
    )
    .await
}

#[sqlx::test]
async fn low_stock_alert_fires_once_per_crossing(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (staff_id, staff) = c.user("staff", Role::Staff).await?;
    let (_, outsider) = c.user("outsider", Role::Staff).await?;
    let (_, d) = c
        .call(
            Method::POST,
            "/depots",
            &admin,
            Some(json!({"code": "D1", "name": "Central"})),
        )
        .await?;
    let depot = id_of(&d)?;
    sqlx::query("INSERT INTO user_depots (user_id, depot_id) VALUES ($1, $2)")
        .bind(staff_id)
        .bind(depot)
        .execute(&c.db)
        .await?;

    let (_, p) = c
        .call(
            Method::POST,
            "/products",
            &admin,
            Some(json!({
                "sku": "SOD", "name": "Soda",
                "base_unit": {"name": "bouteille", "price_retail": "650"}
            })),
        )
        .await?;
    let product = id_of(&p)?;
    let pk = p["packagings"][0]["id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let (st, body) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/stock/adjustments"),
            &admin,
            Some(json!({
                "idempotency_key": "stock-init-soda", "reason": "init",
                "lines": [{"packaging_id": pk, "quantity": 5, "unit_cost": "400"}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{body}");
    let (st, body) = c
        .call(
            Method::PUT,
            &format!("/depots/{depot}/stock/{product}/threshold"),
            &admin,
            Some(json!({"min_quantity_base": 3})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{body}");

    // 5 → 3 : franchissement (3 ≤ seuil 3) → alerte pour l'Admin et le membre du dépôt.
    let (st, body) = sell(&c, &admin, depot, &pk, "vente-soda-0001", 2).await?;
    assert_eq!(st, StatusCode::CREATED, "{body}");
    // Une vente ne peut pas franchir le seuil (3 → 2 refusé) : la sortie passe par un ajustement,
    // qui reste autorisé sous le seuil. Déjà sous le seuil : pas de nouvelle alerte.
    let (st, body) = sell(&c, &admin, depot, &pk, "vente-soda-0002", 1).await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(body["error"]["code"], "BELOW_THRESHOLD", "{body}");
    let (st, body) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/stock/adjustments"),
            &admin,
            Some(json!({
                "idempotency_key": "sortie-soda-0002", "reason": "casse",
                "lines": [{"packaging_id": pk, "quantity": -1}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{body}");

    let (st, list) = c.call(Method::GET, "/notifications", &admin, None).await?;
    assert_eq!(st, StatusCode::OK, "{list}");
    assert_eq!(list["unread_count"], 1, "{list}");
    assert_eq!(list["items"].as_array().map(Vec::len), Some(1), "{list}");
    assert_eq!(list["items"][0]["kind"], "low_stock");
    assert!(
        list["items"][0]["message"]
            .as_str()
            .unwrap_or_default()
            .contains("Soda"),
        "{list}"
    );
    let notif = id_of(&list["items"][0])?;

    let (st, staff_list) = c.call(Method::GET, "/notifications", &staff, None).await?;
    assert_eq!(st, StatusCode::OK, "{staff_list}");
    assert_eq!(staff_list["unread_count"], 1, "{staff_list}");

    let (st, out_list) = c
        .call(Method::GET, "/notifications", &outsider, None)
        .await?;
    assert_eq!(st, StatusCode::OK, "{out_list}");
    assert_eq!(out_list["unread_count"], 0, "{out_list}");

    // Un autre utilisateur ne peut pas marquer la notification de l'Admin.
    let (st, _) = c
        .call(
            Method::POST,
            &format!("/notifications/{notif}/read"),
            &outsider,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::NOT_FOUND);

    // Marquage lu (idempotent), puis plus de non lues.
    for _ in 0..2 {
        let (st, _) = c
            .call(
                Method::POST,
                &format!("/notifications/{notif}/read"),
                &admin,
                None,
            )
            .await?;
        assert_eq!(st, StatusCode::NO_CONTENT);
    }
    let (_, list) = c
        .call(Method::GET, "/notifications?unread_only=true", &admin, None)
        .await?;
    assert_eq!(list["unread_count"], 0);
    assert_eq!(list["items"].as_array().map(Vec::len), Some(0), "{list}");

    // Tout marquer lu : rien à faire après le premier marquage.
    let (st, all) = c
        .call(Method::POST, "/notifications/read-all", &staff, None)
        .await?;
    assert_eq!(st, StatusCode::OK, "{all}");
    assert_eq!(all["updated"], 1);
    let (_, all) = c
        .call(Method::POST, "/notifications/read-all", &staff, None)
        .await?;
    assert_eq!(all["updated"], 0);
    Ok(())
}
