//! Service `pull` (sans route) : curseur, pierres tombales, pagination, transaction tardive.
mod common;

use std::collections::HashSet;

use axum::http::{Method, StatusCode};
use common::{Ctx, R};
use gstock27_backend::{errors::AppError, models::user::Role, services::sync_pull_service::pull};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

async fn product(c: &Ctx, admin: &str, sku: &str) -> R<Uuid> {
    let (st, p) = c
        .call(
            Method::POST,
            "/products",
            admin,
            Some(json!({
                "sku": sku, "name": "Bière",
                "base_unit": {"name": "bouteille", "price_retail": "650"}
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{p}");
    Ok(p["id"].as_str().ok_or("id")?.parse()?)
}

/// Une modification postérieure au curseur remonte au pull suivant.
#[sqlx::test]
async fn changed_product_is_returned_after_cursor(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let depot = Uuid::new_v4();
    let pid = product(&c, &admin, "BRA").await?;

    let first = pull(&c.db, depot, None, 500).await?;
    assert!(first.changes.products.iter().any(|p| p.id == pid));

    sqlx::query("UPDATE products SET name = 'Eau' WHERE id = $1")
        .bind(pid)
        .execute(&c.db)
        .await?;
    let second = pull(&c.db, depot, Some(&first.cursor), 500).await?;
    let changed = second
        .changes
        .products
        .iter()
        .find(|p| p.id == pid)
        .ok_or("produit modifié absent du pull")?;
    assert_eq!(changed.name, "Eau");
    Ok(())
}

/// Un article désactivé revient avec `is_active: false` (pierre tombale), jamais silencieusement.
#[sqlx::test]
async fn deactivated_product_comes_back_as_tombstone(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let depot = Uuid::new_v4();
    let pid = product(&c, &admin, "BRA").await?;
    let first = pull(&c.db, depot, None, 500).await?;

    sqlx::query("UPDATE products SET is_active = false WHERE id = $1")
        .bind(pid)
        .execute(&c.db)
        .await?;
    let second = pull(&c.db, depot, Some(&first.cursor), 500).await?;
    let gone = second
        .changes
        .products
        .iter()
        .find(|p| p.id == pid)
        .ok_or("pierre tombale absente")?;
    assert!(!gone.is_active);
    Ok(())
}

/// Un import écrit des milliers de lignes au même `updated_at` : aucune ne doit être perdue
/// ni dupliquée au cours d'un cycle, malgré la pagination.
#[sqlx::test]
async fn pages_cover_rows_sharing_one_timestamp(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let depot = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO products (sku, name, track_stock) \
         SELECT 'S' || g, 'Article ' || g, true FROM generate_series(1, 1200) g",
    )
    .execute(&c.db)
    .await?;

    let mut seen: Vec<Uuid> = Vec::new();
    let mut cursor: Option<String> = None;
    for _ in 0..20 {
        let page = pull(&c.db, depot, cursor.as_deref(), 500).await?;
        seen.extend(page.changes.products.iter().map(|p| p.id));
        cursor = Some(page.cursor);
        if !page.has_more {
            break;
        }
    }
    let distinct: HashSet<Uuid> = seen.iter().copied().collect();
    assert_eq!(seen.len(), 1200, "aucune ligne dupliquée dans le cycle");
    assert_eq!(distinct.len(), 1200, "aucune ligne perdue");
    Ok(())
}

/// Une transaction committée après le premier pull : la ligne doit arriver au pull suivant
/// (le chevauchement couvre les écritures tardives).
#[sqlx::test]
async fn late_commit_reaches_next_pull(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let depot = Uuid::new_v4();
    let pid = product(&c, &admin, "BRA").await?;
    let first = pull(&c.db, depot, None, 500).await?;

    let mut tx = c.db.begin().await?;
    sqlx::query("UPDATE products SET name = 'Tardif' WHERE id = $1")
        .bind(pid)
        .execute(&mut *tx)
        .await?;
    let during = pull(&c.db, depot, Some(&first.cursor), 500).await?;
    assert!(
        during.changes.products.iter().all(|p| p.name != "Tardif"),
        "une écriture non committée ne doit pas être visible"
    );
    tx.commit().await?;

    let after = pull(&c.db, depot, Some(&during.cursor), 500).await?;
    assert!(
        after
            .changes
            .products
            .iter()
            .any(|p| p.id == pid && p.name == "Tardif"),
        "la ligne committée après le pull doit remonter"
    );
    Ok(())
}

/// Route HTTP : accès au dépôt contrôlé, pagination exposée, erreurs 400.
#[sqlx::test]
async fn route_checks_depot_access_and_paginates(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, staff) = c.user("staff", Role::Staff).await?;
    let (st, d) = c
        .call(
            Method::POST,
            "/depots",
            &admin,
            Some(json!({"code": "D1", "name": "Central"})),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{d}");
    let depot: Uuid = d["id"].as_str().ok_or("id")?.parse()?;
    product(&c, &admin, "BRA").await?;
    product(&c, &admin, "EAU").await?;

    let (st, page) = c
        .call(
            Method::GET,
            &format!("/depots/{depot}/sync/pull?limit=1"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{page}");
    assert_eq!(page["has_more"], true);
    assert_eq!(
        page["changes"]["products"].as_array().map(Vec::len),
        Some(1)
    );
    let cursor = page["cursor"].as_str().ok_or("cursor")?;

    let (st, _) = c
        .call(
            Method::GET,
            &format!("/depots/{depot}/sync/pull?limit=10&cursor={cursor}"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::OK);

    let (st, _) = c
        .call(
            Method::GET,
            &format!("/depots/{depot}/sync/pull"),
            &staff,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN, "Staff sans accès au dépôt");

    let (st, _) = c
        .call(
            Method::GET,
            &format!("/depots/{depot}/sync/pull?cursor=zz"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    Ok(())
}

/// Une composition modifiée seule (l'article n'est pas touché) remonte au pull : l'emballage
/// parent est daté au changement.
#[sqlx::test]
async fn composition_change_returns_packaging(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let depot = Uuid::new_v4();
    let (st, p) = c
        .call(
            Method::POST,
            "/products",
            &admin,
            Some(json!({
                "sku": "BRA", "name": "Bière",
                "base_unit": {"name": "bouteille", "price_retail": "650"}
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{p}");
    let pid: Uuid = p["id"].as_str().ok_or("id")?.parse()?;
    let pk: Uuid = p["packagings"][0]["id"].as_str().ok_or("pk")?.parse()?;
    let (st, k) = c
        .call(
            Method::POST,
            "/containers",
            &admin,
            Some(json!({"code": "CAS", "name": "Casier", "deposit_price": "500"})),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{k}");
    let cid: Uuid = k["id"].as_str().ok_or("id")?.parse()?;

    // Emballage ancien (horodatage reculé de 2 h) : hors fenêtre de chevauchement une fois le
    // curseur avancé par un article récent. Sans la datation de l'emballage parent, il
    // n'est pas renvoyé.
    sqlx::query("ALTER TABLE product_packagings DISABLE TRIGGER packagings_set_updated_at")
        .execute(&c.db)
        .await?;
    sqlx::query(
        "UPDATE product_packagings SET updated_at = now() - interval '2 hours' WHERE id = $1",
    )
    .bind(pk)
    .execute(&c.db)
    .await?;
    sqlx::query("ALTER TABLE product_packagings ENABLE TRIGGER packagings_set_updated_at")
        .execute(&c.db)
        .await?;
    let (st, p2) = c
        .call(
            Method::POST,
            "/products",
            &admin,
            Some(json!({
                "sku": "EAU", "name": "Eau",
                "base_unit": {"name": "bouteille", "price_retail": "300"}
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{p2}");

    let first = pull(&c.db, depot, None, 500).await?;
    let (st, v) = c
        .call(
            Method::PUT,
            &format!("/products/{pid}/packagings/{pk}/containers"),
            &admin,
            Some(json!({"items": [{"container_id": cid, "quantity": 1}]})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{v}");

    let second = pull(&c.db, depot, Some(&first.cursor), 500).await?;
    let row = second
        .changes
        .packagings
        .iter()
        .find(|x| x.id == pk)
        .ok_or("emballage absent après changement de composition")?;
    assert_eq!(row.containers.len(), 1);
    assert_eq!(row.containers[0].container_id, cid);
    Ok(())
}

#[sqlx::test]
async fn rejects_bad_limit_and_cursor(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let depot = Uuid::new_v4();
    let zero = pull(&c.db, depot, None, 0).await;
    assert!(matches!(zero, Err(AppError::BadRequest(_))));
    let huge = pull(&c.db, depot, None, 2001).await;
    assert!(matches!(huge, Err(AppError::BadRequest(_))));
    let junk = pull(&c.db, depot, Some("zz"), 10).await;
    assert!(matches!(junk, Err(AppError::BadRequest(_))));
    Ok(())
}
