//! Plan de comptes et affectations comptables (Admin) : plan initial, défauts par dépôt /
//! trésorerie / catégorie, surcharge et retour au défaut, validation.
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

async fn depot(c: &Ctx, admin: &str, code: &str) -> R<Uuid> {
    let (s, v) = c
        .call(
            Method::POST,
            "/depots",
            admin,
            Some(json!({"code": code, "name": code})),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    id_of(&v)
}

async fn mappings(c: &Ctx, admin: &str) -> R<Vec<Value>> {
    let (s, v) = c
        .call(Method::GET, "/accounting/mappings", admin, None)
        .await?;
    assert_eq!(s, StatusCode::OK, "{v}");
    Ok(v.as_array().ok_or("liste")?.clone())
}

fn find<'a>(rows: &'a [Value], role: &str, key: Option<&str>) -> R<&'a Value> {
    rows.iter()
        .find(|r| r["role"] == role && r["key_id"].as_str() == key)
        .ok_or_else(|| format!("affectation {role}/{key:?} absente").into())
}

#[sqlx::test]
async fn chart_is_seeded_and_admin_only(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, sup) = c.user("sup", Role::Superuser).await?;
    let (_, staff) = c.user("vendeur", Role::Staff).await?;
    let (s, v) = c
        .call(Method::GET, "/accounting/accounts", &admin, None)
        .await?;
    assert_eq!(s, StatusCode::OK, "{v}");
    let rows = v.as_array().ok_or("liste")?;
    assert_eq!(rows.len(), 25); // 24 + 4719 (reprise, 0025)
    assert!(rows.iter().any(|r| r["number"] == "701"
        && r["label"] == "Ventes de marchandises"
        && r["is_active"] == true));
    for t in [&sup, &staff] {
        for (m, u) in [
            (Method::GET, "/accounting/accounts"),
            (Method::GET, "/accounting/mappings"),
        ] {
            let (s, _) = c.call(m, u, t, None).await?;
            assert_eq!(s, StatusCode::FORBIDDEN);
        }
        let (s, _) = c
            .call(
                Method::POST,
                "/accounting/accounts",
                t,
                Some(json!({"number": "571", "label": "Caisse"})),
            )
            .await?;
        assert_eq!(s, StatusCode::FORBIDDEN);
    }
    Ok(())
}

#[sqlx::test]
async fn mappings_default_per_depot_bank_and_category(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let d1 = depot(&c, &admin, "D1").await?;
    let d2 = depot(&c, &admin, "D2").await?;
    let (s, bank) = c
        .call(
            Method::POST,
            "/treasury/accounts",
            &admin,
            Some(json!({"name": "Compte courant", "bank_name": "BICIGUI"})),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{bank}");
    let bank_id = id_of(&bank)?.to_string();
    let safe2: Uuid = sqlx::query_scalar("SELECT id FROM treasury_accounts WHERE depot_id = $1")
        .bind(d2)
        .fetch_one(&c.db)
        .await?;
    let cat: Uuid = sqlx::query_scalar("SELECT id FROM expense_categories WHERE name = 'Loyer'")
        .fetch_one(&c.db)
        .await?;

    let rows = mappings(&c, &admin).await?;
    let expect = [
        ("cash_register", Some(d1.to_string()), "571101", "Caisse D1"),
        ("cash_register", Some(d2.to_string()), "571102", "Caisse D2"),
        ("treasury", Some(safe2.to_string()), "571202", "Coffre D2"),
        ("treasury", Some(bank_id), "521101", "Banque BICIGUI"),
        (
            "expense_category",
            Some(cat.to_string()),
            "6222",
            "Locations de bâtiments",
        ),
        ("customers", None, "411", "Clients"),
        (
            "opening_balance",
            None,
            "4719",
            "Reprise des soldes d'ouverture",
        ),
    ];
    for (role, key, number, label) in expect {
        let r = find(&rows, role, key.as_deref())?;
        assert_eq!(r["account_number"], number, "{r}");
        assert_eq!(r["account_label"], label, "{r}");
        assert_eq!(r["is_default"], true, "{r}");
    }
    assert!(rows.iter().all(|r| r["is_default"] == true));
    // 16 rôles sans clé + 2 caisses + 3 trésoreries + 9 catégories.
    assert_eq!(rows.len(), 16 + 2 + 3 + 9);
    Ok(())
}

#[sqlx::test]
async fn mapping_override_and_reset(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let d1 = depot(&c, &admin, "D1").await?;
    let key = d1.to_string();
    let (s, v) = c
        .call(
            Method::POST,
            "/accounting/accounts",
            &admin,
            Some(json!({"number": "571", "label": "Caisse"})),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (s, _) = c
        .call(
            Method::POST,
            "/accounting/accounts",
            &admin,
            Some(json!({"number": "571", "label": "Caisse"})),
        )
        .await?;
    assert_eq!(s, StatusCode::CONFLICT);

    let put = |body: Value| {
        let (c, admin) = (&c, &admin);
        async move {
            c.call(Method::PUT, "/accounting/mappings", admin, Some(body))
                .await
        }
    };
    let (s, v) =
        put(json!({"role": "cash_register", "key_id": d1, "account_number": "571"})).await?;
    assert_eq!(s, StatusCode::OK, "{v}");
    let rows = mappings(&c, &admin).await?;
    let r = find(&rows, "cash_register", Some(&key))?;
    assert_eq!(
        (r["account_number"].as_str(), r["is_default"].as_bool()),
        (Some("571"), Some(false))
    );
    assert_eq!(r["account_label"], "Caisse");

    for body in [
        json!({"role": "cash_register", "key_id": d1, "account_number": "999"}),
        json!({"role": "cash_register", "account_number": "571"}),
        json!({"role": "cash_register", "key_id": Uuid::new_v4(), "account_number": "571"}),
        json!({"role": "customers", "key_id": d1, "account_number": "571"}),
        json!({"role": "inconnu", "account_number": "571"}),
    ] {
        let (s, v) = put(body.clone()).await?;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{body} {v}");
    }

    // Désactiver ou supprimer un compte affecté : refusé.
    let (s, _) = c
        .call(Method::DELETE, "/accounting/accounts/571", &admin, None)
        .await?;
    assert_eq!(s, StatusCode::CONFLICT);
    let (s, _) = c
        .call(
            Method::PATCH,
            "/accounting/accounts/571",
            &admin,
            Some(json!({"is_active": false})),
        )
        .await?;
    assert_eq!(s, StatusCode::CONFLICT);

    let (s, v) =
        put(json!({"role": "cash_register", "key_id": d1, "account_number": null})).await?;
    assert_eq!(s, StatusCode::OK, "{v}");
    let rows = mappings(&c, &admin).await?;
    let r = find(&rows, "cash_register", Some(&key))?;
    assert_eq!(
        (r["account_number"].as_str(), r["is_default"].as_bool()),
        (Some("571101"), Some(true))
    );

    let (s, _) = c
        .call(Method::DELETE, "/accounting/accounts/571", &admin, None)
        .await?;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, _) = c
        .call(Method::DELETE, "/accounting/accounts/571", &admin, None)
        .await?;
    assert_eq!(s, StatusCode::NOT_FOUND);

    let actions = c.audit_actions().await?;
    assert!(actions.iter().any(|a| a == "accounting.mapping"));
    assert!(actions.iter().any(|a| a == "accounting.account"));
    Ok(())
}

#[sqlx::test]
async fn account_number_validation(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    for body in [
        json!({"number": "7A1", "label": "X"}),
        json!({"number": "7", "label": "X"}),
        json!({"number": "1234567890123", "label": "X"}),
        json!({"number": "7011", "label": "  "}),
    ] {
        let (s, v) = c
            .call(
                Method::POST,
                "/accounting/accounts",
                &admin,
                Some(body.clone()),
            )
            .await?;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{body} {v}");
    }
    // Compte libre (aucune affectation, même par défaut) : désactivable.
    let (s, v) = c
        .call(
            Method::POST,
            "/accounting/accounts",
            &admin,
            Some(json!({"number": "7019", "label": "Ventes diverses"})),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (s, v) = c
        .call(
            Method::PATCH,
            "/accounting/accounts/7019",
            &admin,
            Some(json!({"is_active": false})),
        )
        .await?;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["is_active"], false);
    // Un compte inactif ne peut plus être affecté.
    let (s, v) = c
        .call(
            Method::PUT,
            "/accounting/mappings",
            &admin,
            Some(json!({"role": "sales_goods", "account_number": "7019"})),
        )
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST, "{v}");
    Ok(())
}

#[sqlx::test]
async fn frozen_lines_are_immutable_and_pin_their_account(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (admin_id, admin) = c.user("admin", Role::Admin).await?;
    let d1 = depot(&c, &admin, "D1").await?;
    let entry = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO accounting_periods (period, closed_at, closed_by, entry_count, debit_total) \
         VALUES ('2026-01-01', now(), $1, 1, 100)",
    )
    .bind(admin_id)
    .execute(&c.db)
    .await?;
    sqlx::query(
        "INSERT INTO journal_entries (id, period, journal, year, seq, number, entry_date, \
         posted_at, depot_id, depot_code, piece, label, source_type, source_id) \
         VALUES ($1, '2026-01-01', 'VE', 2026, 1, 'VE-2026-000001', '2026-01-05', now(), $2, \
         'D1', 'D1-V2026-000001', 'Vente', 'sale', 'x')",
    )
    .bind(entry)
    .bind(d1)
    .execute(&c.db)
    .await?;
    for (n, acc, d, cr) in [(1, "411", 100, 0), (2, "701", 0, 100)] {
        sqlx::query(
            "INSERT INTO journal_lines (entry_id, line_no, account_number, account_label, label, \
             debit, credit) VALUES ($1, $2, $3, 'x', 'x', $4, $5)",
        )
        .bind(entry)
        .bind(n)
        .bind(acc)
        .bind(d)
        .bind(cr)
        .execute(&c.db)
        .await?;
    }
    // Ligne à deux montants : refusée.
    assert!(
        sqlx::query(
            "INSERT INTO journal_lines (entry_id, line_no, account_number, account_label, label, \
             debit, credit) VALUES ($1, 3, '411', 'x', 'x', 1, 1)",
        )
        .bind(entry)
        .execute(&c.db)
        .await
        .is_err()
    );
    for sql in [
        "UPDATE journal_lines SET label = 'y'",
        "DELETE FROM journal_lines",
        "UPDATE journal_entries SET label = 'y'",
        "DELETE FROM journal_entries",
        "UPDATE accounting_periods SET entry_count = 2",
        "DELETE FROM accounting_periods",
    ] {
        assert!(sqlx::query(sql).execute(&c.db).await.is_err(), "{sql}");
    }
    // Compte présent dans une écriture figée : ni suppression ni marqué « non utilisé ».
    let (s, _) = c
        .call(Method::DELETE, "/accounting/accounts/701", &admin, None)
        .await?;
    assert_eq!(s, StatusCode::CONFLICT);
    let (_, v) = c
        .call(Method::GET, "/accounting/accounts", &admin, None)
        .await?;
    let used = |n: &str| {
        v.as_array()
            .and_then(|a| a.iter().find(|r| r["number"] == n))
            .map(|r| r["used"].clone())
    };
    assert_eq!(used("701"), Some(json!(true)));
    let (s, v) = c
        .call(
            Method::POST,
            "/accounting/accounts",
            &admin,
            Some(json!({"number": "7019", "label": "Libre"})),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(v["used"], false);
    Ok(())
}

/// Revue (mineure 5) : un compte cible d'une affectation, même par défaut, ne se désactive ni ne
/// se supprime ; il est marqué « utilisé ».
#[sqlx::test]
async fn default_target_accounts_are_protected(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (s, v) = c
        .call(
            Method::PATCH,
            "/accounting/accounts/701",
            &admin,
            Some(json!({"is_active": false})),
        )
        .await?;
    assert_eq!(s, StatusCode::CONFLICT, "{v}");
    let (s, v) = c
        .call(Method::DELETE, "/accounting/accounts/411", &admin, None)
        .await?;
    assert_eq!(s, StatusCode::CONFLICT, "{v}");
    let (_, v) = c
        .call(Method::GET, "/accounting/accounts", &admin, None)
        .await?;
    let used = |n: &str| {
        v.as_array()
            .and_then(|a| a.iter().find(|r| r["number"] == n))
            .map(|r| r["used"].clone())
    };
    assert_eq!(used("411"), Some(json!(true)));
    assert_eq!(used("4719"), Some(json!(true)));
    assert_eq!(used("701"), Some(json!(true)));
    // Rôle réaffecté : l'ancien défaut redevient libre.
    let (s, v) = c
        .call(
            Method::POST,
            "/accounting/accounts",
            &admin,
            Some(json!({"number": "7011", "label": "Ventes boissons"})),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (s, v) = c
        .call(
            Method::PUT,
            "/accounting/mappings",
            &admin,
            Some(json!({"role": "sales_goods", "account_number": "7011"})),
        )
        .await?;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (s, v) = c
        .call(
            Method::PATCH,
            "/accounting/accounts/701",
            &admin,
            Some(json!({"is_active": false})),
        )
        .await?;
    assert_eq!(s, StatusCode::OK, "{v}");
    Ok(())
}

/// Revue (mineure 9) : suppression / modification d'un compte attendent la fin d'une clôture.
#[sqlx::test]
async fn account_changes_wait_for_close_lock(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (s, v) = c
        .call(
            Method::POST,
            "/accounting/accounts",
            &admin,
            Some(json!({"number": "7019", "label": "Libre"})),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let mut tx = c.db.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext('accounting.close'))")
        .execute(&mut *tx)
        .await?;
    let waiting = tokio::time::timeout(
        std::time::Duration::from_millis(500),
        c.call(Method::DELETE, "/accounting/accounts/7019", &admin, None),
    )
    .await;
    assert!(
        waiting.is_err(),
        "la suppression n'attend pas le verrou de clôture"
    );
    tx.commit().await?;
    let (s, v) = c
        .call(Method::DELETE, "/accounting/accounts/7019", &admin, None)
        .await?;
    assert_eq!(s, StatusCode::NO_CONTENT, "{v}");
    Ok(())
}
