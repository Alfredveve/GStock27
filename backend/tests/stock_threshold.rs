//! Seuil de réserve : une vente ne peut pas faire descendre le stock sous le seuil du produit.
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

/// Dépôt, produit « Bouteille » (prix 650, coût 500) et stock initial de `quantity` unités.
async fn setup(c: &Ctx, admin: &str, quantity: i64) -> R<(Uuid, Uuid, String)> {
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
            Some(json!({
                "sku": "BTL", "name": "Bouteille seuil",
                "base_unit": {"name": "bouteille", "price_retail": "650"}
            })),
        )
        .await?;
    let product = id_of(&p)?;
    let base = p["packagings"][0]["id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let (st, body) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/stock/adjustments"),
            admin,
            Some(json!({
                "idempotency_key": "init-btl-01", "reason": "stock initial",
                "lines": [{"packaging_id": base, "quantity": quantity, "unit_cost": "500"}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{body}");
    Ok((depot, product, base))
}

async fn set_threshold(c: &Ctx, admin: &str, depot: Uuid, product: Uuid, min: Value) -> R {
    let (st, body) = c
        .call(
            Method::PUT,
            &format!("/depots/{depot}/stock/{product}/threshold"),
            admin,
            Some(json!({ "min_quantity_base": min })),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{body}");
    Ok(())
}

async fn sell(c: &Ctx, admin: &str, depot: Uuid, base: &str, key: &str) -> R<(StatusCode, Value)> {
    c.call(
        Method::POST,
        &format!("/depots/{depot}/sales"),
        admin,
        Some(json!({
            "customer_id": common::WALK_IN,
            "idempotency_key": key,
            "lines": [{"packaging_id": base, "quantity": 1}],
            "payments": [{"method": "bank_transfer", "amount": "650"}],
        })),
    )
    .await
}

#[sqlx::test]
async fn sale_cannot_take_stock_below_threshold_even_for_admin(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (depot, product, base) = setup(&c, &admin, 11).await?;
    set_threshold(&c, &admin, depot, product, json!(10)).await?;

    // Stock 11, seuil 10 : la 11ᵉ unité est vendable (stock 10 = seuil).
    let (st, v) = sell(&c, &admin, depot, &base, "seuil-vente-01").await?;
    assert_eq!(st, StatusCode::CREATED, "{v}");

    // Stock 10 = seuil : plus aucune vente, pas même pour un Admin.
    let (st, v) = sell(&c, &admin, depot, &base, "seuil-vente-02").await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "{v}");
    assert_eq!(v["error"]["code"], "BELOW_THRESHOLD", "{v}");
    let message = v["error"]["message"].as_str().unwrap_or_default();
    assert!(message.contains("Bouteille seuil"), "produit nommé : {v}");
    assert!(message.contains("seuil de 10"), "{v}");

    // Seuil retiré : la vente redevient possible.
    set_threshold(&c, &admin, depot, product, Value::Null).await?;
    let (st, v) = sell(&c, &admin, depot, &base, "seuil-vente-03").await?;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    Ok(())
}

/// Hors ligne, la vente est déjà faite au comptoir : elle ne doit pas être refusée par le seuil
/// (sinon toute la synchronisation échoue). En ligne, la même vente reste refusée.
#[sqlx::test]
async fn offline_sale_may_cross_threshold(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (depot, product, base) = setup(&c, &admin, 10).await?;
    set_threshold(&c, &admin, depot, product, json!(10)).await?;

    let (st, v) = sell(&c, &admin, depot, &base, "seuil-hl-online").await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "{v}");
    assert_eq!(v["error"]["code"], "BELOW_THRESHOLD", "{v}");

    let (st, s) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/cash-sessions"),
            &admin,
            Some(json!({"opening_float": "0"})),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{s}");
    let (st, v) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/sync/push"),
            &admin,
            Some(json!({"operations": [{
                "operation_id": Uuid::new_v4(),
                "kind": "sale",
                "client_created_at": "2026-12-11T10:42:05Z",
                "offline_ref": "HL-D1-0001",
                "sale": {
                    "customer_id": common::WALK_IN,
                    "price_type": "retail",
                    "lines": [{"packaging_id": base, "quantity": 1, "unit_price": "650"}],
                    "payments": [{"method": "cash", "amount": "650"}]
                }
            }]})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["results"][0]["status"], "applied", "{v}");
    Ok(())
}
