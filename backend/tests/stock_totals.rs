//! Totaux de stock par produit (`GET /stock/totals`) : somme des dépôts visibles, détail par
//! dépôt, droits (Admin = dépôts actifs, sinon `user_depots`), recherche.
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

/// Deux dépôts et une bière (casier de 24). D1 : 2 casiers à 12 000 (48 bouteilles, 24 000).
/// D2 : 1 casier à 12 000 (24 bouteilles, 12 000). Renvoie (d1, d2, casier).
async fn setup(c: &Ctx, admin: &str) -> R<(Uuid, Uuid, String)> {
    let mut depots = Vec::new();
    for code in ["D1", "D2"] {
        let (_, d) = c
            .call(
                Method::POST,
                "/depots",
                admin,
                Some(json!({"code": code, "name": code})),
            )
            .await?;
        depots.push(id_of(&d)?);
    }
    let (s, p) = c
        .call(
            Method::POST,
            "/products",
            admin,
            Some(json!({
                "sku": "BRA", "name": "Bière", "base_unit": {"name": "bouteille"},
                "packagings": [{"name": "casier", "units_per_package": 24}]
            })),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{p}");
    // `packagings` contient aussi l'unité de base : on cherche le casier par son nom.
    let casier = p["packagings"]
        .as_array()
        .and_then(|a| a.iter().find(|x| x["name"] == "casier"))
        .and_then(|x| x["id"].as_str())
        .unwrap_or_default()
        .to_string();
    for (i, (depot, qty)) in [(depots[0], 2), (depots[1], 1)].into_iter().enumerate() {
        let (s, r) = c
            .call(
                Method::POST,
                &format!("/depots/{depot}/stock/adjustments"),
                admin,
                Some(json!({
                    "idempotency_key": format!("totals-entree-{i}"),
                    "reason": "test",
                    "lines": [{"packaging_id": casier, "quantity": qty, "unit_cost": "12000"}]
                })),
            )
            .await?;
        assert_eq!(s, StatusCode::OK, "{r}");
    }
    Ok((depots[0], depots[1], casier))
}

/// Ligne du produit dans la réponse de `/stock/totals`.
fn line(page: &Value) -> Option<&Value> {
    page["items"].as_array().and_then(|a| a.first())
}

async fn totals(c: &Ctx, token: &str, query: &str) -> R<Value> {
    let (s, v) = c
        .call(Method::GET, &format!("/stock/totals{query}"), token, None)
        .await?;
    assert_eq!(s, StatusCode::OK, "{v}");
    Ok(v)
}

#[sqlx::test]
async fn admin_sees_sum_of_all_active_depots(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_d1, _d2, _) = setup(&c, &admin).await?;

    let page = totals(&c, &admin, "").await?;
    let l = line(&page).ok_or("aucun total")?;
    assert_eq!(l["quantity_base"], json!(72), "{page}");
    assert_eq!(l["stock_value"], json!("36000"), "{page}");
    let depots = l["depots"].as_array().ok_or("depots")?;
    assert_eq!(depots.len(), 2, "{page}");
    let d1 = depots
        .iter()
        .find(|x| x["depot_code"] == "D1")
        .ok_or("D1")?;
    assert_eq!(d1["quantity_base"], json!(48), "{page}");
    assert_eq!(d1["stock_value"], json!("24000"), "{page}");
    Ok(())
}

#[sqlx::test]
async fn superuser_sees_only_assigned_depots(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (sup_id, sup) = c.user("sup", Role::Superuser).await?;
    let (d1, _d2, _) = setup(&c, &admin).await?;
    sqlx::query("INSERT INTO user_depots (user_id, depot_id) VALUES ($1, $2)")
        .bind(sup_id)
        .bind(d1)
        .execute(&c.db)
        .await?;

    let page = totals(&c, &sup, "").await?;
    let l = line(&page).ok_or("aucun total")?;
    assert_eq!(l["quantity_base"], json!(48), "{page}");
    assert_eq!(l["stock_value"], json!("24000"), "{page}");
    assert_eq!(l["depots"].as_array().map(Vec::len), Some(1), "{page}");
    Ok(())
}

#[sqlx::test]
async fn inactive_depot_is_excluded(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_d1, d2, _) = setup(&c, &admin).await?;
    sqlx::query("UPDATE depots SET is_active = false WHERE id = $1")
        .bind(d2)
        .execute(&c.db)
        .await?;

    let page = totals(&c, &admin, "").await?;
    let l = line(&page).ok_or("aucun total")?;
    assert_eq!(l["quantity_base"], json!(48), "{page}");
    assert_eq!(l["depots"].as_array().map(Vec::len), Some(1), "{page}");
    Ok(())
}

#[sqlx::test]
async fn search_filters_by_name_or_sku(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    setup(&c, &admin).await?;

    let hit = totals(&c, &admin, "?search=bi%C3%A8re").await?;
    assert_eq!(hit["items"].as_array().map(Vec::len), Some(1), "{hit}");
    let miss = totals(&c, &admin, "?search=inexistant").await?;
    assert_eq!(miss["items"], json!([]), "{miss}");
    Ok(())
}
