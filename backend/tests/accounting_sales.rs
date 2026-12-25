//! Brouillard comptable : ventes, paiements, annulations, retours.
mod accounting_common;
mod common;

use accounting_common::{entry_lines, find_entry, journal, row, sell, shop};
use axum::http::{Method, StatusCode};
use common::{Ctx, R};
use gstock27_backend::models::user::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn cash_sale_with_change(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let sh = shop(&c, &admin).await?;
    let sale = sell(
        &c,
        &admin,
        sh.depot,
        "vente-0001",
        None,
        &[(&sh.soda_pk, 2)],
        &[("cash", "1500")],
    )
    .await?;
    let j = journal(&c, &admin, None).await?;
    let id = sale.to_string();
    assert_eq!(j["provisional"], true);
    assert_eq!(
        entry_lines(&j, "sale", &id),
        vec![
            row("411", Some("COMPTOIR"), "1300", "0"),
            row("701", None, "0", "1300")
        ]
    );
    assert_eq!(
        entry_lines(&j, "sale_payment", &id),
        vec![
            row("411", Some("COMPTOIR"), "0", "1300"),
            row("571101", None, "1300", "0")
        ]
    );
    let e = find_entry(&j, "sale_payment", &id).ok_or("paiement")?;
    assert_eq!(
        (e["journal"].as_str(), e["number"].is_null()),
        (Some("CA"), true)
    );
    assert_eq!(find_entry(&j, "sale", &id).ok_or("vente")?["journal"], "VE");
    assert_eq!(e["depot_code"], "D1");
    Ok(())
}

#[sqlx::test]
async fn mixed_sale_goods_service_credit_mobile(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let sh = shop(&c, &admin).await?;
    let sale = sell(
        &c,
        &admin,
        sh.depot,
        "vente-0002",
        Some(sh.customer),
        &[(&sh.soda_pk, 1), (&sh.wash_pk, 1)],
        &[("mobile_money", "1000"), ("credit", "650")],
    )
    .await?;
    let j = journal(&c, &admin, None).await?;
    let id = sale.to_string();
    assert_eq!(
        entry_lines(&j, "sale", &id),
        vec![
            row("411", Some("C1"), "1650", "0"),
            row("701", None, "0", "650"),
            row("706", None, "0", "1000")
        ]
    );
    assert_eq!(
        entry_lines(&j, "sale_payment", &id),
        vec![
            row("411", Some("C1"), "0", "1000"),
            row("5851", None, "1000", "0")
        ]
    );
    assert_eq!(
        find_entry(&j, "sale_payment", &id).ok_or("paiement")?["journal"],
        "OD"
    );
    Ok(())
}

#[sqlx::test]
async fn cancelled_sale_reverses_at_cancel_date(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let sh = shop(&c, &admin).await?;
    let sale = sell(
        &c,
        &admin,
        sh.depot,
        "vente-0003",
        None,
        &[(&sh.soda_pk, 1)],
        &[("cash", "650")],
    )
    .await?;
    let (s, v) = c
        .call(
            Method::POST,
            &format!("/sales/{sale}/cancel"),
            &admin,
            Some(json!({"reason": "erreur"})),
        )
        .await?;
    assert_eq!(s, StatusCode::OK, "{v}");
    let j = journal(&c, &admin, None).await?;
    let id = sale.to_string();
    assert_eq!(
        entry_lines(&j, "sale_cancel", &id),
        vec![
            row("411", Some("COMPTOIR"), "0", "650"),
            row("701", None, "650", "0")
        ]
    );
    assert_eq!(
        entry_lines(&j, "sale_payment_cancel", &id),
        vec![
            row("411", Some("COMPTOIR"), "650", "0"),
            row("571101", None, "0", "650")
        ]
    );
    assert_eq!(
        find_entry(&j, "sale_payment_cancel", &id).ok_or("annulation")?["journal"],
        "CA"
    );
    // Σ des quatre écritures = 0 sur chaque compte.
    let mut net = std::collections::BTreeMap::new();
    for st in ["sale", "sale_payment", "sale_cancel", "sale_payment_cancel"] {
        for (acc, _, d, cr) in entry_lines(&j, st, &id) {
            let d: i64 = d.parse()?;
            let cr: i64 = cr.parse()?;
            *net.entry(acc).or_insert(0i64) += d - cr;
        }
    }
    assert!(!net.is_empty() && net.values().all(|v| *v == 0), "{net:?}");
    Ok(())
}

#[sqlx::test]
async fn return_cash_and_other(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let sh = shop(&c, &admin).await?;
    let sale = sell(
        &c,
        &admin,
        sh.depot,
        "vente-0004",
        Some(sh.customer),
        &[(&sh.soda_pk, 2)],
        &[("cash", "1300")],
    )
    .await?;
    let (_, detail) = c
        .call(Method::GET, &format!("/sales/{sale}"), &admin, None)
        .await?;
    let line = detail["lines"][0]["id"]
        .as_str()
        .ok_or("ligne")?
        .to_string();
    let mut ids = Vec::new();
    for (key, method) in [("retour-0001", "cash"), ("retour-0002", "other")] {
        let (s, r) = c
            .call(
                Method::POST,
                &format!("/sales/{sale}/returns"),
                &admin,
                Some(
                    json!({"idempotency_key": key, "reason": "défaut", "refund_method": method,
                            "lines": [{"sale_line_id": line, "quantity": 1}]}),
                ),
            )
            .await?;
        assert_eq!(s, StatusCode::CREATED, "{r}");
        ids.push(r["id"].as_str().ok_or("id")?.to_string());
    }
    let j = journal(&c, &admin, None).await?;
    for id in &ids {
        assert_eq!(
            entry_lines(&j, "sale_return", id),
            vec![
                row("411", Some("C1"), "0", "650"),
                row("701", None, "650", "0")
            ]
        );
    }
    assert_eq!(
        entry_lines(&j, "sale_return_refund", &ids[0]),
        vec![
            row("411", Some("C1"), "650", "0"),
            row("571101", None, "0", "650")
        ]
    );
    assert_eq!(
        find_entry(&j, "sale_return_refund", &ids[0]).ok_or("rbt")?["journal"],
        "CA"
    );
    assert_eq!(
        entry_lines(&j, "sale_return_refund", &ids[1]),
        vec![
            row("411", Some("C1"), "650", "0"),
            row("4718", None, "0", "650")
        ]
    );
    assert_eq!(
        find_entry(&j, "sale_return_refund", &ids[1]).ok_or("rbt")?["journal"],
        "OD"
    );
    Ok(())
}

#[sqlx::test]
async fn every_entry_balanced_and_admin_only(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, sup) = c.user("sup", Role::Superuser).await?;
    let sh = shop(&c, &admin).await?;
    sell(
        &c,
        &admin,
        sh.depot,
        "vente-0005",
        Some(sh.customer),
        &[(&sh.soda_pk, 3), (&sh.wash_pk, 1)],
        &[("cash", "2000"), ("credit", "950")],
    )
    .await?;
    let j = journal(&c, &admin, None).await?;
    let entries = j["entries"].as_array().ok_or("entrées")?;
    assert!(!entries.is_empty());
    assert!(
        entries
            .iter()
            .all(|e| e["debit_total"] == e["credit_total"])
    );
    let (s, _) = c
        .call(Method::GET, "/accounting/journal", &sup, None)
        .await?;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = c
        .call(
            Method::GET,
            "/accounting/journal?period=2099-01",
            &admin,
            None,
        )
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    let (s, _) = c
        .call(
            Method::GET,
            "/accounting/journal?period=2026-13",
            &admin,
            None,
        )
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    Ok(())
}

/// Revue (mineure 8) : `COMPTOIR` est l'auxiliaire des ventes anonymes, réservé aux clients.
#[sqlx::test]
async fn counter_code_is_reserved(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    for code in ["COMPTOIR", "comptoir", " Comptoir "] {
        let (s, v) = c
            .call(
                Method::POST,
                "/customers",
                &admin,
                Some(json!({"phone": "0600000000", "code": code, "name": "X"})),
            )
            .await?;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{code} : {v}");
    }
    let (s, v) = c
        .call(
            Method::POST,
            "/customers",
            &admin,
            Some(json!({"phone": "0600000000", "code": "C2", "name": "X"})),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (s, v) = c
        .call(
            Method::PATCH,
            &format!("/customers/{}", v["id"].as_str().unwrap_or_default()),
            &admin,
            Some(json!({"code": "Comptoir"})),
        )
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST, "{v}");
    Ok(())
}
