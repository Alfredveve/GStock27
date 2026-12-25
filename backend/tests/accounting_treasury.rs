//! Brouillard comptable : caisse ↔ coffre, écarts de caisse, banque, dépenses, variation de stock.
mod accounting_common;
mod common;

use accounting_common::{
    Shop, balance, depot_setup, entries_by_type, entry_lines, journal, open_session, row, sell,
};
use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

async fn close(c: &Ctx, token: &str, session: Uuid, counted: &str) -> R {
    let (s, r) = c
        .call(
            Method::POST,
            &format!("/cash-sessions/{session}/close"),
            token,
            Some(json!({"counted_cash": counted})),
        )
        .await?;
    assert_eq!(s, StatusCode::OK, "{r}");
    Ok(())
}

/// Vendeur Staff rattaché au dépôt.
async fn staff(c: &Ctx, admin: &str, name: &str, depot: Uuid) -> R<String> {
    let (id, token) = c.user(name, Role::Staff).await?;
    let (s, r) = c
        .call(
            Method::PATCH,
            &format!("/users/{id}"),
            admin,
            Some(json!({"depot_ids": [depot]})),
        )
        .await?;
    assert_eq!(s, StatusCode::OK, "{r}");
    Ok(token)
}

async fn safe_id(c: &Ctx, admin: &str) -> R<Uuid> {
    let (_, a) = c
        .call(Method::GET, "/treasury/accounts", admin, None)
        .await?;
    let safe = a
        .as_array()
        .and_then(|v| v.iter().find(|x| x["kind"] == "safe"))
        .ok_or("coffre")?;
    id_of(safe)
}

async fn bank(c: &Ctx, admin: &str) -> R<Uuid> {
    let (s, b) = c
        .call(
            Method::POST,
            "/treasury/accounts",
            admin,
            Some(
                json!({"name": "Compte courant", "bank_name": "BICIGUI", "account_number": "0012"}),
            ),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{b}");
    id_of(&b)
}

async fn transfer(c: &Ctx, admin: &str, from: Uuid, to: Uuid, amount: &str) -> R {
    let (s, r) = c
        .call(
            Method::POST,
            "/treasury/transfers",
            admin,
            Some(
                json!({"idempotency_key": "versement-01", "from_account_id": from,
                        "to_account_id": to, "amount": amount, "reference": "BRD-12"}),
            ),
        )
        .await?;
    assert!(s.is_success(), "{s} {r}");
    Ok(())
}

async fn category(c: &Ctx, admin: &str, name: &str) -> R<String> {
    let (_, cats) = c
        .call(Method::GET, "/expense-categories", admin, None)
        .await?;
    Ok(cats
        .as_array()
        .and_then(|v| v.iter().find(|x| x["name"] == name))
        .and_then(|x| x["id"].as_str())
        .ok_or("catégorie")?
        .to_string())
}

async fn expense(c: &Ctx, admin: &str, sh: &Shop, amount: &str, account: Option<Uuid>) -> R<Uuid> {
    let mut body = json!({"idempotency_key": format!("depense-{amount}"),
                          "category_id": category(c, admin, "Loyer").await?, "amount": amount,
                          "payee": "Bailleur", "reason": "loyer du mois"});
    if let Some(a) = account {
        body["account_id"] = json!(a);
    }
    let (s, e) = c
        .call(
            Method::POST,
            &format!("/depots/{}/expenses", sh.depot),
            admin,
            Some(body),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{e}");
    id_of(&e)
}

fn lines_of(j: &Value, source_type: &str) -> Vec<Vec<accounting_common::Row>> {
    let mut v: Vec<_> = entries_by_type(j, source_type)
        .into_iter()
        .map(|(_, _, l)| l)
        .collect();
    v.sort();
    v
}

#[sqlx::test]
async fn cash_session_open_close(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let sh = depot_setup(&c, &admin, 100, "50000").await?;
    let session = open_session(&c, &admin, sh.depot, "10000").await?;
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
    close(&c, &admin, session, "10650").await?;
    let j = journal(&c, &admin, None).await?;
    let mut expected = vec![
        vec![
            row("471", None, "0", "50000"),
            row("571201", None, "50000", "0"),
        ],
        vec![
            row("571101", None, "10000", "0"),
            row("571201", None, "0", "10000"),
        ],
        vec![
            row("571101", None, "0", "10650"),
            row("571201", None, "10650", "0"),
        ],
    ];
    expected.sort();
    assert_eq!(lines_of(&j, "treasury"), expected);
    let piece = format!("CS-{}", &session.to_string()[..8]);
    let entries = entries_by_type(&j, "treasury");
    assert_eq!(
        entries
            .iter()
            .filter(|(jn, p, _)| jn == "CA" && *p == piece)
            .count(),
        2,
        "{entries:?}"
    );
    assert!(entries.iter().any(|(_, p, _)| p.starts_with("TR-")));
    assert_eq!(balance(&j, "571101", None), Decimal::ZERO);
    Ok(())
}

#[sqlx::test]
async fn cash_close_shortage_and_surplus(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let sh = depot_setup(&c, &admin, 100, "50000").await?;
    let a = open_session(&c, &admin, sh.depot, "0").await?;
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
    close(&c, &admin, a, "600").await?;
    let seller = staff(&c, &admin, "vendeur", sh.depot).await?;
    let b = open_session(&c, &seller, sh.depot, "0").await?;
    sell(
        &c,
        &seller,
        sh.depot,
        "vente-0002",
        None,
        &[(&sh.soda_pk, 1)],
        &[("cash", "650")],
    )
    .await?;
    close(&c, &seller, b, "700").await?;
    let j = journal(&c, &admin, None).await?;
    assert_eq!(
        entry_lines(&j, "cash_shortage", &a.to_string()),
        vec![row("571101", None, "0", "50"), row("6588", None, "50", "0")]
    );
    let shortages = entries_by_type(&j, "cash_shortage");
    assert_eq!(
        shortages.len(),
        1,
        "excédent jamais comptabilisé : {shortages:?}"
    );
    assert_eq!(shortages[0].0, "CA");
    assert_eq!(shortages[0].1, format!("CS-{}", &a.to_string()[..8]));
    let closes: Vec<_> = lines_of(&j, "treasury")
        .into_iter()
        .filter(|l| l.iter().any(|r| r.0 == "571101" && r.3 != "0"))
        .collect();
    assert_eq!(
        closes,
        vec![
            vec![
                row("571101", None, "0", "600"),
                row("571201", None, "600", "0")
            ],
            vec![
                row("571101", None, "0", "650"),
                row("571201", None, "650", "0")
            ],
        ]
    );
    assert_eq!(balance(&j, "571101", None), Decimal::ZERO);
    Ok(())
}

#[sqlx::test]
async fn bank_transfer_and_expense(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let sh = depot_setup(&c, &admin, 0, "50000").await?;
    let safe = safe_id(&c, &admin).await?;
    let bank = bank(&c, &admin).await?;
    transfer(&c, &admin, safe, bank, "20000").await?;
    let exp = expense(&c, &admin, &sh, "5000", Some(bank)).await?;
    let (s, r) = c
        .call(
            Method::POST,
            &format!("/expenses/{exp}/cancel"),
            &admin,
            Some(json!({"reason": "doublon"})),
        )
        .await?;
    assert_eq!(s, StatusCode::OK, "{r}");
    let j = journal(&c, &admin, None).await?;
    let transfers = entries_by_type(&j, "treasury_transfer");
    assert_eq!(transfers.len(), 1, "{transfers:?}");
    assert_eq!(transfers[0].0, "BQ");
    assert!(transfers[0].1.starts_with("VIR-"));
    assert_eq!(
        transfers[0].2,
        vec![
            row("521101", None, "20000", "0"),
            row("571201", None, "0", "20000")
        ]
    );
    let id = exp.to_string();
    assert_eq!(
        entry_lines(&j, "expense", &id),
        vec![
            row("521101", None, "0", "5000"),
            row("6222", None, "5000", "0")
        ]
    );
    assert_eq!(
        entry_lines(&j, "expense_cancel", &id),
        vec![
            row("521101", None, "5000", "0"),
            row("6222", None, "0", "5000")
        ]
    );
    let e = entries_by_type(&j, "expense");
    assert_eq!(e[0].0, "BQ");
    // Mouvements de versement et de dépense non relus comme `treasury` : seul l'apport initial.
    assert_eq!(entries_by_type(&j, "treasury").len(), 1);
    Ok(())
}

#[sqlx::test]
async fn stock_variation_per_depot(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let sh = depot_setup(&c, &admin, 10, "50000").await?;
    open_session(&c, &admin, sh.depot, "0").await?;
    sell(
        &c,
        &admin,
        sh.depot,
        "vente-0001",
        None,
        &[(&sh.soda_pk, 2)],
        &[("cash", "1300")],
    )
    .await?;
    let j = journal(&c, &admin, None).await?;
    let month = j["period"].as_str().ok_or("période")?.to_string();
    let v = entries_by_type(&j, "stock_variation");
    assert_eq!(v.len(), 1, "{v:?}");
    let (jn, piece, lines) = &v[0];
    assert_eq!(jn, "OD");
    assert_eq!(piece, &format!("STK-{month}-D1"));
    assert_eq!(
        lines,
        &vec![row("31", None, "3200", "0"), row("6031", None, "0", "3200")]
    );
    // Dernière écriture du mois, datée du dernier jour.
    let entries = j["entries"].as_array().ok_or("entrées")?;
    let last = entries.last().ok_or("vide")?;
    assert_eq!(last["source_type"], "stock_variation");
    let last_day: String = sqlx::query_scalar(
        "SELECT ((date_trunc('month', now() AT TIME ZONE 'UTC') + interval '1 month - 1 day')::date)::text",
    )
    .fetch_one(&c.db)
    .await?;
    assert_eq!(last["date"].as_str(), Some(last_day.as_str()));
    Ok(())
}

#[sqlx::test]
async fn balances_match_operational_ledgers(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let sh = depot_setup(&c, &admin, 100, "100000").await?;
    let session = open_session(&c, &admin, sh.depot, "5000").await?;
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
    let credit_sale = sell(
        &c,
        &admin,
        sh.depot,
        "vente-0002",
        Some(sh.customer),
        &[(&sh.soda_pk, 3)],
        &[("credit", "1950")],
    )
    .await?;
    sell(
        &c,
        &admin,
        sh.depot,
        "vente-0003",
        Some(sh.customer),
        &[(&sh.wash_pk, 1)],
        &[("mobile_money", "1000")],
    )
    .await?;
    let (s, r) = c
        .call(
            Method::POST,
            &format!("/customers/{}/payments", sh.customer),
            &admin,
            Some(
                json!({"idempotency_key": "regl-0000001", "depot_id": sh.depot,
                        "method": "cash", "amount": "1000"}),
            ),
        )
        .await?;
    assert!(s.is_success(), "{r}");
    let (_, su) = c
        .call(
            Method::POST,
            "/suppliers",
            &admin,
            Some(json!({"code": "F1", "name": "Brasserie"})),
        )
        .await?;
    let supplier = id_of(&su)?;
    let (s, p) = c
        .call(
            Method::POST,
            &format!("/depots/{}/purchases", sh.depot),
            &admin,
            Some(
                json!({"idempotency_key": "achat-000001", "supplier_id": supplier,
                        "lines": [{"packaging_id": sh.soda_pk, "quantity": 10, "unit_cost": "400"}],
                        "payments": [{"method": "cash", "amount": "1000"}]}),
            ),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{p}");
    let (_, detail) = c
        .call(Method::GET, &format!("/sales/{credit_sale}"), &admin, None)
        .await?;
    let line = detail["lines"][0]["id"]
        .as_str()
        .ok_or("ligne")?
        .to_string();
    let (s, r) = c
        .call(
            Method::POST,
            &format!("/sales/{credit_sale}/returns"),
            &admin,
            Some(json!({"idempotency_key": "retour-0001", "reason": "défaut", "refund_method": "credit",
                        "lines": [{"sale_line_id": line, "quantity": 1}]})),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{r}");
    expense(&c, &admin, &sh, "2000", None).await?;
    let safe = safe_id(&c, &admin).await?;
    let bank = bank(&c, &admin).await?;
    transfer(&c, &admin, safe, bank, "30000").await?;
    let (_, cur) = c
        .call(Method::GET, "/cash-sessions/current", &admin, None)
        .await?;
    let expected = cur["current_cash"].as_str().ok_or("espèces")?.to_string();
    close(&c, &admin, session, &expected).await?;

    let j = journal(&c, &admin, None).await?;
    let dec = |s: String| s.parse::<Decimal>();
    let cust: String = sqlx::query_scalar("SELECT balance::text FROM customers WHERE code = 'C1'")
        .fetch_one(&c.db)
        .await?;
    assert_eq!(balance(&j, "411", Some("C1")), dec(cust)?);
    let supp: String = sqlx::query_scalar("SELECT balance::text FROM suppliers WHERE code = 'F1'")
        .fetch_one(&c.db)
        .await?;
    assert_eq!(-balance(&j, "401", Some("F1")), dec(supp)?);
    for (account, id) in [("571201", safe), ("521101", bank)] {
        let b: String =
            sqlx::query_scalar("SELECT balance::text FROM treasury_accounts WHERE id = $1")
                .bind(id)
                .fetch_one(&c.db)
                .await?;
        assert_eq!(balance(&j, account, None), dec(b)?, "{account}");
    }
    assert_eq!(balance(&j, "571101", None), Decimal::ZERO);
    let dec_v = |v: &Value| {
        v.as_str()
            .and_then(|s| s.parse::<Decimal>().ok())
            .unwrap_or_default()
    };
    let entries = j["entries"].as_array().ok_or("entrées")?;
    let debit: Decimal = entries.iter().map(|e| dec_v(&e["debit_total"])).sum();
    let credit: Decimal = entries.iter().map(|e| dec_v(&e["credit_total"])).sum();
    assert_eq!(debit, credit);
    assert!(
        entries
            .iter()
            .all(|e| e["debit_total"] == e["credit_total"])
    );
    Ok(())
}
