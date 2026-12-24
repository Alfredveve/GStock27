//! Deux niveaux de conditionnement : détail (unité de base) et un gros (colis).
//! Valeurs par défaut (gros non saisi = référence de l'unité × unités), refus d'un gros
//! inférieur à l'unité, au plus un gros actif par produit, marge d'une vente en gros.
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

/// Bière : bouteille détail (prix 650, achat 400), casier de 24 sans prix saisi.
fn biere() -> Value {
    json!({
        "sku": "BRA-65-2N",
        "name": "Bière 65cl",
        "base_unit": {"name": "bouteille", "price_retail": "650", "purchase_price": "400"},
        "packagings": [{"name": "casier", "units_per_package": 24}]
    })
}

fn packaging_id(product: &Value, units: i64) -> R<String> {
    product["packagings"]
        .as_array()
        .and_then(|a| a.iter().find(|p| p["units_per_package"] == units))
        .and_then(|p| p["id"].as_str())
        .map(str::to_owned)
        .ok_or_else(|| "conditionnement introuvable".into())
}

#[sqlx::test]
async fn wholesale_prices_default_to_unit_times_units(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (s, v) = c
        .call(Method::POST, "/products", &admin, Some(biere()))
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    // Casier : vente 650 × 24 = 15600 ; achat 400 × 24 = 9600 (non saisis).
    let gros = &v["packagings"][1];
    assert_eq!(gros["units_per_package"], 24);
    assert_eq!(gros["price_wholesale"], "15600");
    assert_eq!(gros["purchase_price"], "9600");
    assert_eq!(gros["price_retail"], Value::Null);
    Ok(())
}

#[sqlx::test]
async fn explicit_wholesale_below_unit_price_is_refused(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    // Produit sans gros : seule la règle de prix est en jeu.
    let (_, p) = c
        .call(
            Method::POST,
            "/products",
            &admin,
            Some(json!({
                "sku": "SOD-2N", "name": "Soda",
                "base_unit": {"name": "canette", "price_retail": "650"}
            })),
        )
        .await?;
    let pid = id_of(&p)?;

    // Pack à 600 < canette à 650 : refusé, message avec la référence unitaire × unités.
    let (s, v) = c
        .call(
            Method::POST,
            &format!("/products/{pid}/packagings"),
            &admin,
            Some(json!({"name": "pack", "units_per_package": 6, "price_wholesale": "600"})),
        )
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST, "{v}");
    assert!(v.to_string().contains("650 × 6 = 3900"), "{v}");
    Ok(())
}

#[sqlx::test]
async fn purchase_price_below_unit_is_refused_at_product_creation(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let mut body = biere();
    body["packagings"][0]["purchase_price"] = json!("300");
    let (s, v) = c
        .call(Method::POST, "/products", &admin, Some(body))
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST, "{v}");
    assert!(v.to_string().contains("400 × 24 = 9600"), "{v}");
    Ok(())
}

#[sqlx::test]
async fn at_most_one_active_wholesale_packaging(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, p) = c
        .call(Method::POST, "/products", &admin, Some(biere()))
        .await?;
    let pid = id_of(&p)?;
    let casier = packaging_id(&p, 24)?;

    // Un second gros actif est refusé.
    let add = json!({"name": "pack", "units_per_package": 6});
    let (s, v) = c
        .call(
            Method::POST,
            &format!("/products/{pid}/packagings"),
            &admin,
            Some(add.clone()),
        )
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST, "{v}");

    // Après désactivation du casier, le pack peut être ajouté.
    let (s, v) = c
        .call(
            Method::PATCH,
            &format!("/products/{pid}/packagings/{casier}"),
            &admin,
            Some(json!({"is_active": false})),
        )
        .await?;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (s, v) = c
        .call(
            Method::POST,
            &format!("/products/{pid}/packagings"),
            &admin,
            Some(add),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    Ok(())
}

#[sqlx::test]
async fn raising_unit_purchase_price_above_wholesale_is_refused(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, p) = c
        .call(Method::POST, "/products", &admin, Some(biere()))
        .await?;
    let pid = id_of(&p)?;
    let base = packaging_id(&p, 1)?;

    // Achat unitaire 10000 > achat du casier 9600 : refusé.
    let (s, v) = c
        .call(
            Method::PATCH,
            &format!("/products/{pid}/packagings/{base}"),
            &admin,
            Some(json!({"purchase_price": "10000"})),
        )
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST, "{v}");
    Ok(())
}

#[sqlx::test]
async fn wholesale_sale_margin_uses_frozen_cost_of_the_package(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, d) = c
        .call(
            Method::POST,
            "/depots",
            &admin,
            Some(json!({"code": "D1", "name": "Central"})),
        )
        .await?;
    let depot: Uuid = id_of(&d)?;
    let (_, p) = c
        .call(Method::POST, "/products", &admin, Some(biere()))
        .await?;
    let casier = packaging_id(&p, 24)?;

    // Entrée de 2 casiers à 9600 le casier (= 400 la bouteille).
    let (s, v) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/stock/adjustments"),
            &admin,
            Some(json!({
                "idempotency_key": "stock-biere-2n-01", "reason": "init",
                "lines": [{"packaging_id": casier, "quantity": 2, "unit_cost": "9600"}]
            })),
        )
        .await?;
    assert_eq!(s, StatusCode::OK, "{v}");

    // Vente d'un casier au prix gros par défaut (15600) : marge = 15600 − 9600 = 6000.
    let (s, sale) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/sales"),
            &admin,
            Some(json!({
                "idempotency_key": "sale-casier-2n-01",
                "price_type": "wholesale",
                "lines": [{"packaging_id": casier, "quantity": 1}],
                "payments": [{"method": "bank_transfer", "amount": "15600"}],
            })),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{sale}");
    let line = &sale["lines"][0];
    assert_eq!(line["line_total"], "15600");
    assert_eq!(line["cost_amount"], "9600");
    Ok(())
}
