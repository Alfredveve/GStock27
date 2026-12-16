//! Schéma de la synchronisation différentielle : horodatage à l'écriture et index de lecture.
mod common;

use axum::http::{Method, StatusCode};
use chrono::{DateTime, Utc};
use common::{Ctx, R};
use gstock27_backend::models::user::Role;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

async fn product(c: &Ctx, admin: &str) -> R<Uuid> {
    let (st, p) = c
        .call(
            Method::POST,
            "/products",
            admin,
            Some(json!({
                "sku": "BRA", "name": "Bière",
                "base_unit": {"name": "bouteille", "price_retail": "650"}
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{p}");
    Ok(p["id"].as_str().ok_or("id")?.parse()?)
}

/// `updated_at` doit refléter l'instant de l'écriture, pas le début de la transaction :
/// sinon un commit tardif porte une date antérieure au curseur déjà remis aux clients.
#[sqlx::test]
async fn updated_at_is_write_time_not_transaction_start(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let pid = product(&c, &admin).await?;

    let mut tx = c.db.begin().await?;
    let started: DateTime<Utc> = sqlx::query_scalar("SELECT now()")
        .fetch_one(&mut *tx)
        .await?;
    std::thread::sleep(std::time::Duration::from_millis(50));
    sqlx::query("UPDATE products SET name = 'Eau' WHERE id = $1")
        .bind(pid)
        .execute(&mut *tx)
        .await?;
    let written: DateTime<Utc> =
        sqlx::query_scalar("SELECT updated_at FROM products WHERE id = $1")
            .bind(pid)
            .fetch_one(&mut *tx)
            .await?;
    tx.commit().await?;

    assert!(
        written > started,
        "updated_at ({written}) doit suivre l'écriture, pas le début de transaction ({started})"
    );
    Ok(())
}

/// Index de lecture du pull : les stocks sont filtrés par dépôt puis par date de modification.
#[sqlx::test]
async fn pull_indexes_exist(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let found: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM pg_indexes WHERE indexname IN \
         ('stock_items_depot_updated_idx', 'stock_balances_depot_updated_idx')",
    )
    .fetch_one(&c.db)
    .await?;
    assert_eq!(found, 2);
    Ok(())
}
