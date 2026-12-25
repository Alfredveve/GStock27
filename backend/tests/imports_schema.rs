//! Schéma de la reprise des données : types `opening`, table `data_imports`, journal `AN`.
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

struct Fx {
    admin_id: Uuid,
    depot: Uuid,
    customer: Uuid,
    supplier: Uuid,
    container: Uuid,
}

async fn fixtures(c: &Ctx) -> R<Fx> {
    let (admin_id, admin) = c.user("admin", Role::Admin).await?;
    let mut ids = Vec::new();
    for (uri, body) in [
        ("/depots", json!({"code": "D1", "name": "Central"})),
        (
            "/customers",
            json!({"phone": "0600000000", "code": "C1", "name": "Bar X"}),
        ),
        ("/suppliers", json!({"code": "F1", "name": "Brasserie"})),
        (
            "/containers",
            json!({"code": "CAS", "name": "Casier 24", "deposit_price": "1500"}),
        ),
    ] {
        let (st, v) = c.call(Method::POST, uri, &admin, Some(body)).await?;
        assert_eq!(st, StatusCode::CREATED, "{uri}: {v}");
        ids.push(id_of(&v)?);
    }
    Ok(Fx {
        admin_id,
        depot: ids[0],
        customer: ids[1],
        supplier: ids[2],
        container: ids[3],
    })
}

#[sqlx::test]
async fn opening_types_accepted(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let f = fixtures(&c).await?;

    sqlx::query(
        "INSERT INTO customer_ledger (customer_id, depot_id, entry_type, amount, user_id) \
         VALUES ($1, $2, 'opening', -1500, $3)",
    )
    .bind(f.customer)
    .bind(f.depot)
    .bind(f.admin_id)
    .execute(&c.db)
    .await?;
    sqlx::query(
        "INSERT INTO supplier_ledger (supplier_id, depot_id, entry_type, amount, user_id) \
         VALUES ($1, $2, 'opening', 2500, $3)",
    )
    .bind(f.supplier)
    .bind(f.depot)
    .bind(f.admin_id)
    .execute(&c.db)
    .await?;
    let import_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO data_imports (id, kind, depot_id, user_id, file_hash, row_count, summary) \
         VALUES ($1, 'stock', $2, $3, 'abc', 2, '{}'::jsonb)",
    )
    .bind(import_id)
    .bind(f.depot)
    .bind(f.admin_id)
    .execute(&c.db)
    .await?;
    sqlx::query(
        "INSERT INTO container_movements \
         (operation_id, depot_id, container_id, movement_type, empty_delta, party_delta, \
          customer_id, user_id) VALUES ($1, $2, $3, 'opening', 0, 12, $4, $5)",
    )
    .bind(import_id)
    .bind(f.depot)
    .bind(f.container)
    .bind(f.customer)
    .bind(f.admin_id)
    .execute(&c.db)
    .await?;
    sqlx::query(
        "INSERT INTO container_movements \
         (operation_id, depot_id, container_id, movement_type, empty_delta, party_delta, user_id) \
         VALUES ($1, $2, $3, 'opening', 50, 0, $4)",
    )
    .bind(import_id)
    .bind(f.depot)
    .bind(f.container)
    .bind(f.admin_id)
    .execute(&c.db)
    .await?;
    sqlx::query(
        "INSERT INTO accounting_periods (period, closed_at, closed_by, entry_count, debit_total) \
         VALUES ('2026-01-01', now(), $1, 1, 10)",
    )
    .bind(f.admin_id)
    .execute(&c.db)
    .await?;
    sqlx::query(
        "INSERT INTO journal_entries (id, period, journal, year, seq, number, entry_date, \
         posted_at, depot_id, depot_code, piece, label, source_type, source_id) \
         VALUES ($1, '2026-01-01', 'AN', 2026, 1, 'AN-2026-000001', '2026-01-15', now(), $2, \
         'D1', 'REP-1', 'Reprise des soldes d''ouverture', 'import', $3)",
    )
    .bind(Uuid::new_v4())
    .bind(f.depot)
    .bind(import_id.to_string())
    .execute(&c.db)
    .await?;
    Ok(())
}

#[sqlx::test]
async fn opening_container_party_rules(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let f = fixtures(&c).await?;
    let insert = |empty: i64, party: i64, customer: Option<Uuid>| {
        sqlx::query(
            "INSERT INTO container_movements \
             (operation_id, depot_id, container_id, movement_type, empty_delta, party_delta, \
              customer_id, user_id) VALUES ($1, $2, $3, 'opening', $4, $5, $6, $7)",
        )
        .bind(Uuid::new_v4())
        .bind(f.depot)
        .bind(f.container)
        .bind(empty)
        .bind(party)
        .bind(customer)
        .bind(f.admin_id)
    };
    // Tiers renseigné : vides interdits.
    assert!(insert(3, 0, Some(f.customer)).execute(&c.db).await.is_err());
    // Sans tiers : solde tiers interdit, vides > 0.
    assert!(insert(0, 3, None).execute(&c.db).await.is_err());
    assert!(insert(-3, 0, None).execute(&c.db).await.is_err());
    // Solde tiers négatif interdit.
    assert!(
        insert(0, -3, Some(f.customer))
            .execute(&c.db)
            .await
            .is_err()
    );
    // Solde client nul (opening) interdit.
    let zero = sqlx::query(
        "INSERT INTO customer_ledger (customer_id, depot_id, entry_type, amount, user_id) \
         VALUES ($1, $2, 'opening', 0, $3)",
    )
    .bind(f.customer)
    .bind(f.depot)
    .bind(f.admin_id)
    .execute(&c.db)
    .await;
    assert!(zero.is_err());
    Ok(())
}
