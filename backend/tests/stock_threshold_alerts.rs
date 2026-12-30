//! Sorties non bloquantes (ajustement de sortie, transfert) : elles passent même sous le seuil,
//! et chaque franchissement vers le bas crée une alerte « Stock faible ».
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

/// Deux dépôts, un produit au dépôt 1 avec `quantity` unités et un seuil de 3.
async fn setup(c: &Ctx, admin: &str, quantity: i64) -> R<(Uuid, Uuid, Uuid, String)> {
    let mut depots = Vec::new();
    for (code, name) in [("D1", "Central"), ("D2", "Annexe")] {
        let (_, d) = c
            .call(
                Method::POST,
                "/depots",
                admin,
                Some(json!({"code": code, "name": name})),
            )
            .await?;
        depots.push(id_of(&d)?);
    }
    let (d1, d2) = (depots[0], depots[1]);
    let (_, p) = c
        .call(
            Method::POST,
            "/products",
            admin,
            Some(json!({
                "sku": "BTL-AL", "name": "Bouteille alerte",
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
            &format!("/depots/{d1}/stock/adjustments"),
            admin,
            Some(json!({
                "idempotency_key": "init-alerte-01", "reason": "stock initial",
                "lines": [{"packaging_id": base, "quantity": quantity, "unit_cost": "500"}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{body}");
    let (st, body) = c
        .call(
            Method::PUT,
            &format!("/depots/{d1}/stock/{product}/threshold"),
            admin,
            Some(json!({"min_quantity_base": 3})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{body}");
    Ok((d1, d2, product, base))
}

async fn unread_low_stock(c: &Ctx, admin: &str) -> R<i64> {
    let (st, list) = c.call(Method::GET, "/notifications", admin, None).await?;
    assert_eq!(st, StatusCode::OK, "{list}");
    let n = list["items"]
        .as_array()
        .map(|a| a.iter().filter(|i| i["kind"] == "low_stock").count())
        .unwrap_or_default();
    Ok(i64::try_from(n).unwrap_or_default())
}

#[sqlx::test]
async fn outbound_adjustment_and_transfer_may_go_below_threshold_and_alert_once_per_crossing(
    db: PgPool,
) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (d1, d2, _product, base) = setup(&c, &admin, 10).await?;

    // Sortie d'ajustement : 10 → 2, sous le seuil 3 : autorisée, une alerte.
    let (st, body) = c
        .call(
            Method::POST,
            &format!("/depots/{d1}/stock/adjustments"),
            &admin,
            Some(json!({
                "idempotency_key": "sortie-alerte-01", "reason": "casse",
                "lines": [{"packaging_id": base, "quantity": -8}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{body}");
    assert_eq!(unread_low_stock(&c, &admin).await?, 1);

    // Nouvelle sortie tant que le stock reste sous le seuil : autorisée, sans nouvelle alerte.
    let (st, body) = c
        .call(
            Method::POST,
            &format!("/depots/{d1}/stock/adjustments"),
            &admin,
            Some(json!({
                "idempotency_key": "sortie-alerte-02", "reason": "casse",
                "lines": [{"packaging_id": base, "quantity": -1}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{body}");
    assert_eq!(unread_low_stock(&c, &admin).await?, 1);

    // Réapprovisionnement puis transfert qui fait repasser le stock sous le seuil : une alerte.
    let (st, body) = c
        .call(
            Method::POST,
            &format!("/depots/{d1}/stock/adjustments"),
            &admin,
            Some(json!({
                "idempotency_key": "entree-alerte-03", "reason": "réception",
                "lines": [{"packaging_id": base, "quantity": 10, "unit_cost": "500"}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{body}");
    let transfer: Value = json!({
        "idempotency_key": "trf-alerte-0001",
        "dest_depot_id": d2,
        "lines": [{"packaging_id": base, "quantity": 9}],
    });
    let (st, t) = c
        .call(
            Method::POST,
            &format!("/depots/{d1}/transfers"),
            &admin,
            Some(transfer),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{t}");
    // Stock 12 → 3 (= seuil) : franchissement vers le bas, alerte n° 2.
    assert_eq!(unread_low_stock(&c, &admin).await?, 2);
    Ok(())
}
