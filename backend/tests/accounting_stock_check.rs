//! Contrôle stock / compta dans `GET /accounting/checks` : le compte de stock doit égaler les
//! mouvements de stock, y compris après une sortie partielle au CUMP.
mod common;

use std::str::FromStr;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

/// Dépôt + bière (bouteille, casier de 24). Renvoie (depot, bouteille, casier).
async fn setup(c: &Ctx, admin: &str) -> R<(Uuid, String, String)> {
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
    Ok((id_of(&d)?, pk("bouteille"), pk("casier")))
}

fn dec(v: &Value) -> Decimal {
    v.as_str()
        .and_then(|s| Decimal::from_str(s).ok())
        .unwrap_or(Decimal::MIN)
}

#[sqlx::test]
async fn stock_reconciliation_balanced_after_partial_removal(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (d, bottle, casier) = setup(&c, &admin).await?;
    let url = format!("/depots/{d}/stock/adjustments");

    // Entrée : 2 casiers à 12 000 → 48 bouteilles, valeur 24 000, CUMP 500.
    let (s, r) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(json!({
                "idempotency_key": "stock-check-entree",
                "reason": "test",
                "lines": [{"packaging_id": casier, "quantity": 2, "unit_cost": "12000"}]
            })),
        )
        .await?;
    assert_eq!(s, StatusCode::OK, "{r}");

    // Sortie partielle : 7 bouteilles au CUMP → 3 500, reste 20 500.
    let (s, r) = c
        .call(
            Method::POST,
            &url,
            &admin,
            Some(json!({
                "idempotency_key": "stock-check-sortie",
                "reason": "test",
                "lines": [{"packaging_id": bottle, "quantity": -7}]
            })),
        )
        .await?;
    assert_eq!(s, StatusCode::OK, "{r}");

    let (s, k) = c
        .call(Method::GET, "/accounting/checks", &admin, None)
        .await?;
    assert_eq!(s, StatusCode::OK, "{k}");
    let sr = &k["stock_reconciliation"];
    assert_eq!(
        dec(&sr["accounting_balance"]),
        Decimal::from(20_500),
        "{sr}"
    );
    assert_eq!(dec(&sr["movements_value"]), Decimal::from(20_500), "{sr}");
    assert_eq!(dec(&sr["stock_value"]), Decimal::from(20_500), "{sr}");
    assert_eq!(dec(&sr["movements_total"]), Decimal::from(20_500), "{sr}");
    assert_eq!(sr["balanced"], json!(true), "{sr}");
    Ok(())
}
