//! Reproduction : `stock_items.stock_value` doit égaler, à la décimale près, la somme des
//! `stock_movements.value_delta` du même (dépôt, produit) après chaque opération.
//! Des coûts non entiers et des sorties partielles au CUMP font perdre de la précision
//! (sortie des chiffres significatifs de `rust_decimal`) : l'écart apparaît dès qu'il y a dérive.
mod common;

use std::str::FromStr;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use rust_decimal::Decimal;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

/// Dépôt + bière (bouteille, casier de 24). Renvoie (depot, product, bouteille, casier).
async fn setup(c: &Ctx, admin: &str) -> R<(Uuid, Uuid, String, String)> {
    let (_, d) = c
        .call(
            Method::POST,
            "/depots",
            admin,
            Some(json!({"code": "D1", "name": "Central"})),
        )
        .await?;
    let (s, p) = c
        .call(
            Method::POST,
            "/products",
            admin,
            Some(json!({
                "sku": "BRA", "name": "Bière",
                "base_unit": {"name": "bouteille"},
                "packagings": [{"name": "casier", "units_per_package": 24}]
            })),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{p}");
    let pk = |name: &str| -> String {
        p["packagings"]
            .as_array()
            .and_then(|a| a.iter().find(|x| x["name"] == name))
            .and_then(|x| x["id"].as_str())
            .unwrap_or_default()
            .to_string()
    };
    Ok((id_of(&d)?, id_of(&p)?, pk("bouteille"), pk("casier")))
}

/// Σ `stock_value` (stock) et Σ `value_delta` (journal) du couple (dépôt, produit).
async fn stock_and_journal(c: &Ctx, depot: Uuid, product: Uuid) -> R<(Decimal, Decimal)> {
    let (stock, journal): (String, String) = sqlx::query_as(
        "SELECT \
           (SELECT stock_value::text FROM stock_items WHERE depot_id = $1 AND product_id = $2), \
           (SELECT COALESCE(SUM(value_delta), 0)::text FROM stock_movements \
             WHERE depot_id = $1 AND product_id = $2)",
    )
    .bind(depot)
    .bind(product)
    .fetch_one(&c.db)
    .await?;
    Ok((Decimal::from_str(&stock)?, Decimal::from_str(&journal)?))
}

#[sqlx::test]
async fn stock_value_matches_movements_exactly(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (d, product, bottle, casier) = setup(&c, &admin).await?;
    let url = format!("/depots/{d}/stock/adjustments");

    // Coûts non entiers : le CUMP n'est jamais exact, les valeurs partielles non plus.
    let costs = [
        "12345.6789",
        "9876.5432",
        "7777.1234",
        "3333.3333",
        "10001.0001",
    ];

    for step in 0..40usize {
        let key = format!("repro-op-{step:03}");
        let lines = if step % 3 == 0 {
            // Entrée de 1 à 4 casiers à un coût non entier.
            json!([{
                "packaging_id": casier,
                "quantity": 1 + (step % 4) as i64,
                "unit_cost": costs[step % costs.len()],
            }])
        } else {
            // Sortie partielle de 1 à 11 bouteilles (déconditionnement si besoin).
            json!([{
                "packaging_id": bottle,
                "quantity": -(1 + ((step * 7) % 11) as i64),
            }])
        };
        let (s, r) = c
            .call(
                Method::POST,
                &url,
                &admin,
                Some(json!({"idempotency_key": key, "reason": "repro", "lines": lines})),
            )
            .await?;
        assert_eq!(s, StatusCode::OK, "étape {step} : {r}");

        let (stock, journal) = stock_and_journal(&c, d, product).await?;
        assert_eq!(
            stock, journal,
            "étape {step} : stock_value {stock} ≠ Σ value_delta {journal}"
        );
    }
    Ok(())
}
