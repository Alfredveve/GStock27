//! Comptabilité : périodes, clôture mensuelle, écritures figées et numérotées.
mod accounting_common;
mod common;

use accounting_common::{find_entry, journal, month, sell, shift_to_previous_month, shop};
use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

async fn close(c: &Ctx, admin: &str, period: &str) -> R<(StatusCode, Value)> {
    c.call(
        Method::POST,
        &format!("/accounting/periods/{period}/close"),
        admin,
        None,
    )
    .await
}

fn numbers(j: &Value) -> Vec<String> {
    j["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|e| e["number"].as_str().map(str::to_string))
        .collect()
}

#[sqlx::test]
async fn close_numbers_and_freezes(db: PgPool) -> R {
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
        &[("cash", "1300")],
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
    let (_, cur) = c
        .call(Method::GET, "/cash-sessions/current", &admin, None)
        .await?;
    let sid = cur["id"].as_str().ok_or("session")?.to_string();
    let counted = cur["current_cash"].as_str().ok_or("espèces")?.to_string();
    let (s, r) = c
        .call(
            Method::POST,
            &format!("/cash-sessions/{sid}/close"),
            &admin,
            Some(json!({"counted_cash": counted})),
        )
        .await?;
    assert_eq!(s, StatusCode::OK, "{r}");
    shift_to_previous_month(&c.db).await?;

    let (current, previous) = (month(&c.db, 0).await?, month(&c.db, -1).await?);
    let (s, periods) = c
        .call(Method::GET, "/accounting/periods", &admin, None)
        .await?;
    assert_eq!(s, StatusCode::OK, "{periods}");
    let listed: Vec<(String, String)> = periods
        .as_array()
        .ok_or("périodes")?
        .iter()
        .map(|p| {
            (
                p["period"].as_str().unwrap_or_default().into(),
                p["status"].as_str().unwrap_or_default().into(),
            )
        })
        .collect();
    assert_eq!(
        listed,
        vec![
            (current.clone(), "open".into()),
            (previous.clone(), "open".into())
        ]
    );

    let (s, v) = close(&c, &admin, &previous).await?;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(
        (v["period"].as_str(), v["status"].as_str()),
        (Some(previous.as_str()), Some("closed"))
    );
    let j = journal(&c, &admin, Some(&previous)).await?;
    assert_eq!(j["provisional"], false);
    let year = &previous[..4];
    let nums = numbers(&j);
    for n in ["VE", "AC", "CA"] {
        assert!(
            nums.contains(&format!("{n}-{year}-000001")),
            "{n} : {nums:?}"
        );
    }
    let entries = j["entries"].as_array().ok_or("entrées")?;
    assert_eq!(
        nums.len(),
        entries.len(),
        "toute écriture figée est numérotée"
    );
    assert!(
        entries
            .iter()
            .all(|e| e["debit_total"] == e["credit_total"])
    );
    assert_eq!(v["entry_count"].as_i64(), Some(entries.len() as i64));

    let err = sqlx::query("UPDATE journal_lines SET debit = 1")
        .execute(&c.db)
        .await;
    assert!(err.is_err(), "lignes figées");
    let err = sqlx::query("DELETE FROM journal_entries")
        .execute(&c.db)
        .await;
    assert!(err.is_err(), "écritures figées");
    assert!(
        c.audit_actions()
            .await?
            .contains(&"accounting.close".to_string())
    );
    Ok(())
}

#[sqlx::test]
async fn close_rules_and_frozen_period(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let current = month(&c.db, 0).await?;
    let (s, _) = close(&c, &admin, &current).await?;
    assert_eq!(s, StatusCode::BAD_REQUEST, "mois courant");
    let (s, _) = close(&c, &admin, "2099-01").await?;
    assert_eq!(s, StatusCode::BAD_REQUEST, "mois futur");

    let sh = shop(&c, &admin).await?;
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
    shift_to_previous_month(&c.db).await?;
    sell(
        &c,
        &admin,
        sh.depot,
        "vente-0002",
        None,
        &[(&sh.soda_pk, 1)],
        &[("cash", "650")],
    )
    .await?;
    shift_to_previous_month(&c.db).await?;
    let (m2, m1) = (month(&c.db, -2).await?, month(&c.db, -1).await?);

    let (s, v) = close(&c, &admin, &m1).await?;
    assert_eq!(s, StatusCode::CONFLICT, "mois précédent ouvert : {v}");
    let (s, v) = close(&c, &admin, &m2).await?;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (s, _) = close(&c, &admin, &m2).await?;
    assert_eq!(s, StatusCode::CONFLICT, "déjà clos");
    let (s, v) = close(&c, &admin, &m1).await?;
    assert_eq!(s, StatusCode::CREATED, "{v}");

    let j1 = journal(&c, &admin, Some(&m1)).await?;
    let ve = if m1[..4] == m2[..4] {
        "000002"
    } else {
        "000001"
    };
    assert!(
        numbers(&j1).contains(&format!("VE-{}-{ve}", &m1[..4])),
        "numérotation continue : {:?}",
        numbers(&j1)
    );
    let before = j1["entries"].as_array().map(Vec::len);

    // Opération enregistrée après la clôture puis datée du mois clos : le mois figé ne bouge pas.
    let late = sell(
        &c,
        &admin,
        sh.depot,
        "vente-0003",
        None,
        &[(&sh.soda_pk, 1)],
        &[("cash", "650")],
    )
    .await?;
    sqlx::query("UPDATE sales SET created_at = created_at - interval '1 month' WHERE id = $1")
        .bind(late)
        .execute(&c.db)
        .await?;
    let j1 = journal(&c, &admin, Some(&m1)).await?;
    assert!(find_entry(&j1, "sale", &late.to_string()).is_none());
    assert_eq!(j1["entries"].as_array().map(Vec::len), before);
    assert_eq!(j1["provisional"], false);
    Ok(())
}

#[sqlx::test]
async fn mapping_change_spares_closed_period(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let sh = shop(&c, &admin).await?;
    let old = sell(
        &c,
        &admin,
        sh.depot,
        "vente-0001",
        None,
        &[(&sh.soda_pk, 1)],
        &[("cash", "650")],
    )
    .await?;
    shift_to_previous_month(&c.db).await?;
    let previous = month(&c.db, -1).await?;
    let (s, v) = close(&c, &admin, &previous).await?;
    assert_eq!(s, StatusCode::CREATED, "{v}");

    let (s, v) = c
        .call(
            Method::POST,
            "/accounting/accounts",
            &admin,
            Some(json!({"number": "7011", "label": "Ventes de boissons"})),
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
    let new = sell(
        &c,
        &admin,
        sh.depot,
        "vente-0002",
        None,
        &[(&sh.soda_pk, 1)],
        &[("cash", "650")],
    )
    .await?;

    let goods = |j: &Value, id: String| -> Option<(String, String)> {
        find_entry(j, "sale", &id)?["lines"]
            .as_array()?
            .iter()
            .find(|l| l["credit"] != "0")
            .map(|l| {
                (
                    l["account"].as_str().unwrap_or_default().to_string(),
                    l["account_label"].as_str().unwrap_or_default().to_string(),
                )
            })
    };
    let closed = journal(&c, &admin, Some(&previous)).await?;
    assert_eq!(
        goods(&closed, old.to_string()),
        Some(("701".into(), "Ventes de marchandises".into()))
    );
    let open = journal(&c, &admin, None).await?;
    assert_eq!(
        goods(&open, new.to_string()),
        Some(("7011".into(), "Ventes de boissons".into()))
    );
    Ok(())
}

#[sqlx::test]
async fn periods_admin_only(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, sup) = c.user("sup", Role::Superuser).await?;
    let (s, _) = c
        .call(Method::GET, "/accounting/periods", &sup, None)
        .await?;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = close(&c, &sup, "2020-01").await?;
    assert_eq!(s, StatusCode::FORBIDDEN);
    // Aucune activité : seul le mois courant.
    let (s, p) = c
        .call(Method::GET, "/accounting/periods", &admin, None)
        .await?;
    assert_eq!(s, StatusCode::OK, "{p}");
    assert_eq!(p.as_array().map(Vec::len), Some(1));
    assert_eq!(
        p[0]["period"].as_str(),
        Some(month(&c.db, 0).await?.as_str())
    );
    Ok(())
}

/// Revue (mineure 4) : un mois sans activité (avant la première opération) ne se clôt pas.
#[sqlx::test]
async fn close_refuses_month_before_activity(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let prev = month(&c.db, -1).await?;
    let (s, v) = close(&c, &admin, &prev).await?;
    assert_eq!(s, StatusCode::BAD_REQUEST, "aucune activité : {v}");
    let sh = shop(&c, &admin).await?;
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
    shift_to_previous_month(&c.db).await?;
    let m2 = month(&c.db, -2).await?;
    let (s, v) = close(&c, &admin, &m2).await?;
    assert_eq!(
        s,
        StatusCode::BAD_REQUEST,
        "avant la première activité : {v}"
    );
    let (s, v) = close(&c, &admin, "2001-01").await?;
    assert_eq!(s, StatusCode::BAD_REQUEST, "{v}");
    let (s, v) = close(&c, &admin, &month(&c.db, -1).await?).await?;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (_, p) = c
        .call(Method::GET, "/accounting/periods", &admin, None)
        .await?;
    assert!(
        p.as_array()
            .is_some_and(|a| a.iter().all(|x| x["period"] != m2.as_str())),
        "{p}"
    );
    Ok(())
}

/// Revue (mineure 3) : le journal figé garde l'ordre du brouillard (vente VE avant son
/// encaissement CA, même horodatage).
#[sqlx::test]
async fn frozen_order_matches_draft(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let sh = shop(&c, &admin).await?;
    for key in ["vente-0001", "vente-0002"] {
        sell(
            &c,
            &admin,
            sh.depot,
            key,
            None,
            &[(&sh.soda_pk, 1)],
            &[("cash", "650")],
        )
        .await?;
    }
    shift_to_previous_month(&c.db).await?;
    let prev = month(&c.db, -1).await?;
    let order = |j: &Value| -> Vec<(String, String)> {
        j["entries"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|e| {
                (
                    e["journal"].as_str().unwrap_or_default().to_string(),
                    e["source_id"].as_str().unwrap_or_default().to_string(),
                )
            })
            .collect()
    };
    let draft = order(&journal(&c, &admin, Some(&prev)).await?);
    assert!(draft.len() >= 4, "{draft:?}");
    let (s, v) = close(&c, &admin, &prev).await?;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let frozen = order(&journal(&c, &admin, Some(&prev)).await?);
    assert_eq!(frozen, draft);
    Ok(())
}

/// Revue (mineure 7) : le serveur indique la seule période clôturable (fuseau métier).
#[sqlx::test]
async fn periods_flag_the_closable_month(db: PgPool) -> R {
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
        &[(&sh.soda_pk, 1)],
        &[("cash", "650")],
    )
    .await?;
    shift_to_previous_month(&c.db).await?;
    let (_, p) = c
        .call(Method::GET, "/accounting/periods", &admin, None)
        .await?;
    let flags: Vec<(String, bool)> = p
        .as_array()
        .into_iter()
        .flatten()
        .map(|x| {
            (
                x["period"].as_str().unwrap_or_default().to_string(),
                x["closable"].as_bool().unwrap_or(false),
            )
        })
        .collect();
    let (cur, prev) = (month(&c.db, 0).await?, month(&c.db, -1).await?);
    assert_eq!(flags, vec![(cur, false), (prev.clone(), true)]);
    let (s, v) = close(&c, &admin, &prev).await?;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (_, p) = c
        .call(Method::GET, "/accounting/periods", &admin, None)
        .await?;
    assert!(
        p.as_array()
            .is_some_and(|a| a.iter().all(|x| x["closable"] == false)),
        "{p}"
    );
    Ok(())
}

async fn audit_codes(c: &Ctx, admin: &str, action: &str) -> R<Vec<Value>> {
    let (s, v) = c
        .call(
            Method::GET,
            &format!("/audit-logs?action={action}"),
            admin,
            None,
        )
        .await?;
    assert_eq!(s, StatusCode::OK, "{v}");
    Ok(v["items"].as_array().cloned().unwrap_or_default())
}

async fn patch(c: &Ctx, path: &str, token: &str, body: Value) -> R<(StatusCode, Value)> {
    c.call(Method::PATCH, path, token, Some(body)).await
}

/// Code client = auxiliaire comptable : modifiable par Admin/Superuser seulement, audité, et
/// figé dès qu'il figure dans une période clôturée (sinon le grand livre du tiers se coupe).
#[sqlx::test]
async fn customer_code_locked_once_closed(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, staff) = c.user("vendeur", Role::Staff).await?;
    let sh = shop(&c, &admin).await?;
    let path = format!("/customers/{}", sh.customer);

    let (s, v) = patch(&c, &path, &staff, json!({"code": "C7"})).await?;
    assert_eq!(s, StatusCode::FORBIDDEN, "vendeur : {v}");
    let (s, v) = patch(&c, &path, &staff, json!({"name": "Bar du coin"})).await?;
    assert_eq!(s, StatusCode::OK, "nom modifiable : {v}");
    let (s, v) = patch(&c, &path, &staff, json!({"code": "C1"})).await?;
    assert_eq!(s, StatusCode::OK, "code inchangé accepté : {v}");

    // Avant toute clôture : renommage permis et audité.
    let (s, v) = patch(&c, &path, &admin, json!({"code": "C2"})).await?;
    assert_eq!(s, StatusCode::OK, "{v}");
    let logs = audit_codes(&c, &admin, "customer.code").await?;
    assert_eq!(logs.len(), 1, "{logs:?}");
    assert_eq!(logs[0]["old_values"]["code"], "C1");
    assert_eq!(logs[0]["new_values"]["code"], "C2");
    assert_eq!(logs[0]["entity_id"], sh.customer.to_string());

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
    let (s, v) = close(&c, &admin, &month(&c.db, -1).await?).await?;
    assert_eq!(s, StatusCode::CREATED, "{v}");

    for code in ["C9", "c2"] {
        let (s, v) = patch(&c, &path, &admin, json!({"code": code})).await?;
        assert_eq!(s, StatusCode::CONFLICT, "{code} : {v}");
    }
    let (s, v) = patch(
        &c,
        &path,
        &admin,
        json!({"code": " C2 ", "phone": "620000000"}),
    )
    .await?;
    assert_eq!(s, StatusCode::OK, "même code, autres champs : {v}");
    assert_eq!(audit_codes(&c, &admin, "customer.code").await?.len(), 1);
    Ok(())
}

#[sqlx::test]
async fn supplier_code_locked_once_closed(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let sh = shop(&c, &admin).await?;
    let (s, su) = c
        .call(
            Method::POST,
            "/suppliers",
            &admin,
            Some(json!({"code": "F1", "name": "Brasserie"})),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{su}");
    let supplier = id_of(&su)?;
    let path = format!("/suppliers/{supplier}");
    let (s, v) = c
        .call(Method::PATCH, &path, &admin, Some(json!({"code": "F2"})))
        .await?;
    assert_eq!(s, StatusCode::OK, "{v}");
    let logs = audit_codes(&c, &admin, "supplier.code").await?;
    assert_eq!(logs.len(), 1, "{logs:?}");
    assert_eq!(logs[0]["old_values"]["code"], "F1");
    assert_eq!(logs[0]["new_values"]["code"], "F2");

    let (s, p) = c
        .call(
            Method::POST,
            &format!("/depots/{}/purchases", sh.depot),
            &admin,
            Some(
                json!({"idempotency_key": "achat-000001", "supplier_id": supplier,
                        "lines": [{"packaging_id": sh.soda_pk, "quantity": 10, "unit_cost": "400"}],
                        "payments": []}),
            ),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{p}");
    shift_to_previous_month(&c.db).await?;
    let (s, v) = close(&c, &admin, &month(&c.db, -1).await?).await?;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let (s, v) = c
        .call(Method::PATCH, &path, &admin, Some(json!({"code": "F3"})))
        .await?;
    assert_eq!(s, StatusCode::CONFLICT, "{v}");
    let (s, v) = c
        .call(
            Method::PATCH,
            &path,
            &admin,
            Some(json!({"name": "Brasserie du Nord"})),
        )
        .await?;
    assert_eq!(s, StatusCode::OK, "{v}");
    Ok(())
}
