//! Comptabilité : grand livre, balance, points à vérifier.
mod accounting_common;
mod common;

use accounting_common::{depot_setup, month, open_session, sell, shift_to_previous_month, shop};
use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of, pdf_text};
use gstock27_backend::models::user::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

async fn get(c: &Ctx, token: &str, uri: &str) -> R<Value> {
    let (s, v) = c.call(Method::GET, uri, token, None).await?;
    assert_eq!(s, StatusCode::OK, "{uri} : {v}");
    Ok(v)
}

#[sqlx::test]
async fn ledger_opening_and_running_balance(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let sh = shop(&c, &admin).await?;
    sell(
        &c,
        &admin,
        sh.depot,
        "vente-0001",
        Some(sh.customer),
        &[(&sh.soda_pk, 1)],
        &[("credit", "650")],
    )
    .await?;
    shift_to_previous_month(&c.db).await?;
    let (s, r) = c
        .call(
            Method::POST,
            &format!("/customers/{}/payments", sh.customer),
            &admin,
            Some(
                json!({"idempotency_key": "regl-0000001", "depot_id": sh.depot,
                        "method": "cash", "amount": "400"}),
            ),
        )
        .await?;
    assert!(s.is_success(), "{r}");

    let l = get(&c, &admin, "/accounting/ledger?account=411&auxiliary=C1").await?;
    assert_eq!(l["account"], "411");
    assert_eq!(l["account_label"], "Clients");
    assert_eq!(l["opening"], "650");
    let lines = l["lines"].as_array().ok_or("lignes")?;
    assert_eq!(lines.len(), 1, "{l}");
    assert_eq!(
        (
            lines[0]["debit"].as_str(),
            lines[0]["credit"].as_str(),
            lines[0]["balance"].as_str()
        ),
        (Some("0"), Some("400"), Some("250"))
    );
    assert_eq!(lines[0]["auxiliary"], "C1");
    assert_eq!(
        (l["debit_total"].as_str(), l["credit_total"].as_str()),
        (Some("0"), Some("400"))
    );
    assert_eq!(l["closing"], "250");

    // Deux mois : la vente reprise en ligne, ouverture nulle.
    let prev = month(&c.db, -1).await?;
    let l = get(
        &c,
        &admin,
        &format!("/accounting/ledger?account=411&auxiliary=C1&from_period={prev}"),
    )
    .await?;
    assert_eq!(
        (l["opening"].as_str(), l["closing"].as_str()),
        (Some("0"), Some("250"))
    );
    assert_eq!(l["lines"].as_array().map(Vec::len), Some(2));
    // Période antérieure à toute activité : ouverture 0.
    let l = get(
        &c,
        &admin,
        "/accounting/ledger?account=411&from_period=2001-01&to_period=2001-02",
    )
    .await?;
    assert_eq!(
        (l["opening"].as_str(), l["closing"].as_str()),
        (Some("0"), Some("0"))
    );

    let (s, _) = c
        .call(Method::GET, "/accounting/ledger", &admin, None)
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST, "compte requis");
    let cur = month(&c.db, 0).await?;
    let (s, _) = c
        .call(
            Method::GET,
            &format!("/accounting/ledger?account=411&from_period={cur}&to_period={prev}"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST, "from > to");
    Ok(())
}

#[sqlx::test]
async fn balance_totals_equal(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, sup) = c.user("sup", Role::Superuser).await?;
    let sh = shop(&c, &admin).await?;
    sell(
        &c,
        &admin,
        sh.depot,
        "vente-0001",
        None,
        &[(&sh.soda_pk, 2)],
        &[("cash", "1500")],
    )
    .await?;
    let (_, su) = c
        .call(
            Method::POST,
            "/suppliers",
            &admin,
            Some(json!({"code": "F1", "name": "Brasserie"})),
        )
        .await?;
    let (s, p) = c
        .call(
            Method::POST,
            &format!("/depots/{}/purchases", sh.depot),
            &admin,
            Some(
                json!({"idempotency_key": "achat-000001", "supplier_id": id_of(&su)?,
                        "lines": [{"packaging_id": sh.soda_pk, "quantity": 10, "unit_cost": "400"}],
                        "payments": []}),
            ),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{p}");

    let b = get(&c, &admin, "/accounting/balance").await?;
    assert_eq!(b["totals"]["debit"], b["totals"]["credit"], "{b}");
    let rows = b["rows"].as_array().ok_or("lignes")?;
    let sales = rows.iter().find(|r| r["account"] == "701").ok_or("701")?;
    assert_eq!(sales["credit"], "1300");
    assert!(rows.iter().all(|r| r["auxiliary"].is_null()));
    let accounts: Vec<&str> = rows.iter().filter_map(|r| r["account"].as_str()).collect();
    let mut sorted = accounts.clone();
    sorted.sort();
    assert_eq!(accounts, sorted, "triées par compte");
    assert_eq!(accounts.iter().filter(|a| **a == "411").count(), 1);

    let b = get(&c, &admin, "/accounting/balance?auxiliaries=true").await?;
    let rows = b["rows"].as_array().ok_or("lignes")?;
    assert!(
        rows.iter()
            .any(|r| r["account"] == "411" && r["auxiliary"] == "PASSAGER"),
        "{b}"
    );
    assert!(
        rows.iter()
            .any(|r| r["account"] == "401" && r["auxiliary"] == "F1"),
        "{b}"
    );
    assert_eq!(b["totals"]["debit"], b["totals"]["credit"]);

    let (s, _) = c
        .call(Method::GET, "/accounting/balance", &sup, None)
        .await?;
    assert_eq!(s, StatusCode::FORBIDDEN);
    Ok(())
}

#[sqlx::test]
async fn checks_list_surplus_and_suspense(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let sh = depot_setup(&c, &admin, 100, "50000").await?;
    let session = open_session(&c, &admin, sh.depot, "0").await?;
    sell(
        &c,
        &admin,
        sh.depot,
        "vente-0001",
        None,
        &[(&sh.soda_pk, 1)],
        &[("cash", "650")],
    )
    .await?;
    let (s, r) = c
        .call(
            Method::POST,
            &format!("/cash-sessions/{session}/close"),
            &admin,
            Some(json!({"counted_cash": "700", "note": "billet trouvé"})),
        )
        .await?;
    assert_eq!(s, StatusCode::OK, "{r}");

    let k = get(&c, &admin, "/accounting/checks").await?;
    let surpluses = k["cash_surpluses"].as_array().ok_or("excédents")?;
    assert_eq!(surpluses.len(), 1, "{k}");
    assert_eq!(surpluses[0]["difference"], "50");
    assert_eq!(surpluses[0]["cash_session_id"], session.to_string());
    assert_eq!(surpluses[0]["depot_code"], "D1");
    assert_eq!(surpluses[0]["closing_note"], "billet trouvé");
    let suspense = k["suspense_entries"].as_array().ok_or("attente")?;
    assert!(!suspense.is_empty(), "{k}");
    assert!(suspense.iter().all(|e| {
        e["lines"]
            .as_array()
            .is_some_and(|ls| ls.iter().any(|l| l["account"] == "471"))
    }));
    assert_eq!(k["offline_shortages"].as_array().map(Vec::len), Some(0));
    Ok(())
}

#[sqlx::test]
async fn journal_csv_format(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let sh = shop(&c, &admin).await?;
    sell(
        &c,
        &admin,
        sh.depot,
        "vente-0001",
        None,
        &[(&sh.soda_pk, 2)],
        &[("cash", "1500")],
    )
    .await?;
    let (s, headers, body) = c
        .raw("/accounting/journal/export?format=csv", &admin)
        .await?;
    assert_eq!(s, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    let period = month(&c.db, 0).await?;
    assert_eq!(
        headers
            .get("content-disposition")
            .and_then(|v| v.to_str().ok()),
        Some(format!("attachment; filename=\"journal-{period}.csv\"").as_str())
    );
    assert_eq!(
        headers.get("cache-control").and_then(|v| v.to_str().ok()),
        Some("no-store")
    );
    assert!(body.starts_with(&[0xEF, 0xBB, 0xBF]), "BOM");
    let text = String::from_utf8(body[3..].to_vec())?;
    let mut lines = text.lines();
    assert_eq!(
        lines.next(),
        Some("journal;numero;date;compte;auxiliaire;libelle;piece;debit;credit;depot")
    );
    let sale = text
        .lines()
        .map(|l| l.split(';').collect::<Vec<_>>())
        .find(|f| f.len() == 10 && f[3] == "701")
        .ok_or("ligne 701")?;
    assert_eq!(sale[0], "VE");
    assert_eq!(sale[1], "", "brouillard : pas de numéro");
    assert_eq!(sale[4], "");
    assert!(sale[5].starts_with("Vente "), "{sale:?}");
    assert_eq!((sale[7], sale[8], sale[9]), ("0", "1300", "D1"));
    // Excel : archive ZIP.
    let (s, _, body) = c
        .raw("/accounting/journal/export?format=xlsx", &admin)
        .await?;
    assert_eq!(s, StatusCode::OK);
    assert!(body.starts_with(b"PK"));
    let (s, _, _) = c
        .raw("/accounting/journal/export?format=pdf", &admin)
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    Ok(())
}

#[sqlx::test]
async fn balance_pdf_and_xlsx(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, sup) = c.user("sup", Role::Superuser).await?;
    let sh = shop(&c, &admin).await?;
    sell(
        &c,
        &admin,
        sh.depot,
        "vente-0001",
        None,
        &[(&sh.soda_pk, 2)],
        &[("cash", "1500")],
    )
    .await?;
    let (s, headers, body) = c
        .raw("/accounting/balance/export?format=pdf", &admin)
        .await?;
    assert_eq!(s, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    assert_eq!(
        headers.get("content-type").and_then(|v| v.to_str().ok()),
        Some("application/pdf")
    );
    let text = pdf_text(&body);
    assert!(text.contains("Montants en FCFA."), "{text}");
    assert!(text.contains("(FCFA)"), "devise dans les en-têtes : {text}");
    assert!(!text.contains("..."), "aucun en-tête tronqué : {text}");
    assert!(text.contains("Provisoire"), "{text}");
    let (s, _, body) = c
        .raw("/accounting/balance/export?format=xlsx", &admin)
        .await?;
    assert_eq!(s, StatusCode::OK);
    assert!(body.starts_with(b"PK"));
    let (s, _, _) = c
        .raw("/accounting/balance/export?format=csv", &admin)
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    let (s, headers, body) = c
        .raw(
            "/accounting/ledger/export?format=pdf&account=411&auxiliary=PASSAGER",
            &admin,
        )
        .await?;
    assert_eq!(s, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    assert!(
        headers
            .get("content-disposition")
            .and_then(|v| v.to_str().ok())
            .is_some_and(|d| d.contains("ledger-411")),
        "{headers:?}"
    );
    assert!(pdf_text(&body).contains("Grand livre"));
    let (s, _, _) = c
        .raw("/accounting/ledger/export?format=xlsx", &admin)
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST, "compte requis");
    let (s, _, _) = c.raw("/accounting/balance/export?format=pdf", &sup).await?;
    assert_eq!(s, StatusCode::FORBIDDEN);
    Ok(())
}

/// Scan HawkScan : un compte contenant CR/LF finissait dans `Content-Disposition` → 500.
#[sqlx::test]
async fn ledger_rejects_malformed_account(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    for account in ["411%0D%0ASet-cookie%3A+x%3D1", "41A", "4", "1234567890123"] {
        let (s, v) = c
            .call(
                Method::GET,
                &format!("/accounting/ledger?account={account}"),
                &admin,
                None,
            )
            .await?;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{account} : {v}");
        let (s, _, body) = c
            .raw(
                &format!("/accounting/ledger/export?format=xlsx&account={account}"),
                &admin,
            )
            .await?;
        assert_eq!(
            s,
            StatusCode::BAD_REQUEST,
            "{account} : {}",
            String::from_utf8_lossy(&body)
        );
    }
    Ok(())
}

/// Revue : code client renommé après une clôture → auxiliaires 411 en désaccord avec le solde client.
#[sqlx::test]
async fn checks_flag_party_code_renamed_after_close(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let sh = shop(&c, &admin).await?;
    sell(
        &c,
        &admin,
        sh.depot,
        "vente-0001",
        Some(sh.customer),
        &[(&sh.soda_pk, 1)],
        &[("credit", "650")],
    )
    .await?;
    shift_to_previous_month(&c.db).await?;
    let k = get(&c, &admin, "/accounting/checks").await?;
    assert_eq!(
        k["party_mismatches"].as_array().map(Vec::len),
        Some(0),
        "{k}"
    );

    let prev = month(&c.db, -1).await?;
    let (s, r) = c
        .call(
            Method::POST,
            &format!("/accounting/periods/{prev}/close"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{r}");
    // L'API refuse ce renommage (code figé) : données antérieures à la règle, simulées en SQL.
    let (s, r) = c
        .call(
            Method::PATCH,
            &format!("/customers/{}", sh.customer),
            &admin,
            Some(json!({"code": "C9"})),
        )
        .await?;
    assert_eq!(s, StatusCode::CONFLICT, "{r}");
    sqlx::query("UPDATE customers SET code = 'C9' WHERE id = $1")
        .bind(sh.customer)
        .execute(&c.db)
        .await?;
    let (s, r) = c
        .call(
            Method::POST,
            &format!("/customers/{}/payments", sh.customer),
            &admin,
            Some(
                json!({"idempotency_key": "regl-0000001", "depot_id": sh.depot,
                        "method": "cash", "amount": "400"}),
            ),
        )
        .await?;
    assert!(s.is_success(), "{r}");

    let k = get(&c, &admin, "/accounting/checks").await?;
    let m = k["party_mismatches"].as_array().ok_or("écarts tiers")?;
    let find = |code: &str| m.iter().find(|x| x["code"] == code).cloned();
    let old = find("C1").ok_or(format!("C1 absent : {k}"))?;
    assert_eq!(old["kind"], "customer");
    assert_eq!(old["name"], Value::Null);
    assert_eq!(old["operational_balance"], Value::Null);
    assert_eq!(old["accounting_balance"], "650");
    let new = find("C9").ok_or(format!("C9 absent : {k}"))?;
    assert_eq!(new["name"], "Bar");
    assert_eq!(new["operational_balance"], "250");
    assert_eq!(new["accounting_balance"], "-400");
    assert_eq!(m.len(), 2, "{k}");
    Ok(())
}

/// Grand livre et balance disent si la plage contient un mois ouvert (bandeau « Provisoire »
/// à l'écran, comme sur les exports).
#[sqlx::test]
async fn ledger_and_balance_flag_open_months(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let sh = shop(&c, &admin).await?;
    sell(
        &c,
        &admin,
        sh.depot,
        "vente-0001",
        Some(sh.customer),
        &[(&sh.soda_pk, 1)],
        &[("credit", "650")],
    )
    .await?;
    shift_to_previous_month(&c.db).await?;
    let prev = month(&c.db, -1).await?;
    let cur = month(&c.db, 0).await?;
    let (s, r) = c
        .call(
            Method::POST,
            &format!("/accounting/periods/{prev}/close"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{r}");
    for (range, provisional) in [
        (format!("from_period={prev}&to_period={prev}"), false),
        (format!("from_period={cur}&to_period={cur}"), true),
        (format!("from_period={prev}&to_period={cur}"), true),
    ] {
        let l = get(
            &c,
            &admin,
            &format!("/accounting/ledger?account=411&{range}"),
        )
        .await?;
        assert_eq!(l["provisional"], provisional, "grand livre {range}");
        let b = get(&c, &admin, &format!("/accounting/balance?{range}")).await?;
        assert_eq!(b["provisional"], provisional, "balance {range}");
    }
    Ok(())
}
