//! Synthèse par dépôt (`GET /stock/depots`) : valeur totale de tous les produits de chaque dépôt
//! accessible, droits (Admin = dépôts actifs, sinon `user_depots`).
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

/// Deux dépôts D1 et D2, une bière (casier de 24). D1 : 2 casiers à 12 000 (24 000).
/// D2 : 1 casier à 12 000 (12 000). Renvoie (d1, d2).
async fn setup(c: &Ctx, admin: &str) -> R<(Uuid, Uuid)> {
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
                    "idempotency_key": format!("depots-entree-{i}"),
                    "reason": "test",
                    "lines": [{"packaging_id": casier, "quantity": qty, "unit_cost": "12000"}]
                })),
            )
            .await?;
        assert_eq!(s, StatusCode::OK, "{r}");
    }
    Ok((depots[0], depots[1]))
}

async fn depot_summaries(c: &Ctx, token: &str) -> R<Vec<Value>> {
    let (s, v) = c.call(Method::GET, "/stock/depots", token, None).await?;
    assert_eq!(s, StatusCode::OK, "{v}");
    Ok(v.as_array().ok_or("réponse non tableau")?.clone())
}

fn by_code<'a>(rows: &'a [Value], code: &str) -> R<&'a Value> {
    rows.iter()
        .find(|x| x["depot_code"] == code)
        .ok_or_else(|| format!("dépôt {code} absent").into())
}

#[sqlx::test]
async fn admin_sees_value_of_each_depot(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    setup(&c, &admin).await?;

    let rows = depot_summaries(&c, &admin).await?;
    assert_eq!(rows.len(), 2, "{rows:?}");
    let d1 = by_code(&rows, "D1")?;
    assert_eq!(d1["stock_value"], json!("24000"), "{rows:?}");
    assert_eq!(d1["products_in_stock"], json!(1), "{rows:?}");
    assert_eq!(d1["to_regularize"], json!(0), "{rows:?}");
    assert_eq!(
        by_code(&rows, "D2")?["stock_value"],
        json!("12000"),
        "{rows:?}"
    );
    Ok(())
}

#[sqlx::test]
async fn superuser_sees_only_assigned_depots(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (sup_id, sup) = c.user("sup", Role::Superuser).await?;
    let (d1, _d2) = setup(&c, &admin).await?;
    sqlx::query("INSERT INTO user_depots (user_id, depot_id) VALUES ($1, $2)")
        .bind(sup_id)
        .bind(d1)
        .execute(&c.db)
        .await?;

    let rows = depot_summaries(&c, &sup).await?;
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0]["depot_code"], json!("D1"), "{rows:?}");
    Ok(())
}

#[sqlx::test]
async fn inactive_depot_is_excluded(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_d1, d2) = setup(&c, &admin).await?;
    sqlx::query("UPDATE depots SET is_active = false WHERE id = $1")
        .bind(d2)
        .execute(&c.db)
        .await?;

    let rows = depot_summaries(&c, &admin).await?;
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0]["depot_code"], json!("D1"), "{rows:?}");
    Ok(())
}
