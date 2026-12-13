//! Comptabilité de la reprise des données : journal `AN` (à-nouveaux de reprise), contrepartie
//! sur le rôle `OpeningBalance` (4719), stock repris hors variation mensuelle.
mod accounting_common;
mod common;

use accounting_common::{balance, entry_lines, journal, month, row, shift_to_previous_month};
use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const CSV: &str = "text/csv";

async fn depot(c: &Ctx, admin: &str) -> R<Uuid> {
    let (st, d) = c
        .call(
            Method::POST,
            "/depots",
            admin,
            Some(json!({"code": "D1", "name": "Central"})),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{d}");
    id_of(&d)
}

async fn import(c: &Ctx, admin: &str, kind: &str, depot: Option<Uuid>, csv: &str) -> R<Value> {
    let depot = depot.map(|d| format!("&depot_id={d}")).unwrap_or_default();
    let (st, v) = c
        .upload(
            &format!("/imports/{kind}?mode=apply&idempotency_key=import-{kind}{depot}"),
            admin,
            CSV,
            csv.as_bytes().to_vec(),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    Ok(v)
}

/// Clients (15000, -2000), fournisseur (30000), stock (184000) repris dans le dépôt.
async fn full_import(c: &Ctx, admin: &str, d: Uuid) -> R<[String; 3]> {
    let cu = import(
        c,
        admin,
        "customers",
        Some(d),
        "Code;Nom;Solde dû\nC001;Maquis;15000\nC002;Bar;-2000\n",
    )
    .await?;
    let su = import(
        c,
        admin,
        "suppliers",
        Some(d),
        "Code;Nom;Solde dû\nF001;Brasserie;30000\n",
    )
    .await?;
    import(
        c,
        admin,
        "products",
        None,
        "SKU;Nom du produit;Conditionnement;Unités par conditionnement\n\
         BIERE;Bière;bouteille;1\nBIERE;Bière;casier;24\n",
    )
    .await?;
    let st = import(
        c,
        admin,
        "stock",
        Some(d),
        "SKU;Conditionnement;Quantité;Coût unitaire\nBIERE;casier;10;18000\nBIERE;bouteille;5;800\n",
    )
    .await?;
    let id = |v: &Value| v["import_id"].as_str().unwrap_or_default().to_string();
    Ok([id(&cu), id(&su), id(&st)])
}

fn an_entries(j: &Value) -> Vec<Value> {
    j["entries"]
        .as_array()
        .map(|a| a.iter().filter(|e| e["journal"] == "AN").cloned().collect())
        .unwrap_or_default()
}

fn dec(v: &Value) -> Decimal {
    v.as_str().and_then(|s| s.parse().ok()).unwrap_or_default()
}

#[sqlx::test]
async fn an_entry_balanced(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let d = depot(&c, &admin).await?;
    let [cu, su, st] = full_import(&c, &admin, d).await?;
    let j = journal(&c, &admin, None).await?;
    let an = an_entries(&j);
    assert_eq!(an.len(), 3, "{j}");
    for e in &an {
        let lines = e["lines"].as_array().cloned().unwrap_or_default();
        let debit: Decimal = lines.iter().map(|l| dec(&l["debit"])).sum();
        let credit: Decimal = lines.iter().map(|l| dec(&l["credit"])).sum();
        assert_eq!(debit, credit, "{e}");
        assert!(
            lines
                .iter()
                .all(|l| dec(&l["debit"]).is_zero() != dec(&l["credit"]).is_zero())
        );
        assert_eq!(e["depot_code"], "D1");
    }
    assert_eq!(
        entry_lines(&j, "import", &cu),
        vec![
            row("411", Some("C001"), "15000", "0"),
            row("411", Some("C002"), "0", "2000"),
            row("4719", None, "0", "13000"),
        ]
    );
    assert_eq!(
        entry_lines(&j, "import", &su),
        vec![
            row("401", Some("F001"), "0", "30000"),
            row("4719", None, "30000", "0"),
        ]
    );
    assert_eq!(
        entry_lines(&j, "import", &st),
        vec![
            row("31", None, "184000", "0"),
            row("4719", None, "0", "184000")
        ]
    );
    assert_eq!(balance(&j, "4719", None), Decimal::from(-167_000));
    Ok(())
}

#[sqlx::test]
async fn opening_stock_not_in_variation(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let d = depot(&c, &admin).await?;
    import(
        &c,
        &admin,
        "products",
        None,
        "SKU;Nom du produit;Conditionnement;Unités par conditionnement\nEAU;Eau;bouteille;1\n",
    )
    .await?;
    import(
        &c,
        &admin,
        "stock",
        Some(d),
        "SKU;Conditionnement;Quantité;Coût unitaire\nEAU;bouteille;100;250\n",
    )
    .await?;
    let j = journal(&c, &admin, None).await?;
    let sources: Vec<&str> = j["entries"]
        .as_array()
        .map(|a| a.iter().filter_map(|e| e["source_type"].as_str()).collect())
        .unwrap_or_default();
    assert_eq!(sources, vec!["import"], "{j}");
    assert_eq!(balance(&j, "31", None), Decimal::from(25_000));
    Ok(())
}

#[sqlx::test]
async fn party_concordance_after_import(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let d = depot(&c, &admin).await?;
    full_import(&c, &admin, d).await?;
    let (st, k) = c
        .call(Method::GET, "/accounting/checks", &admin, None)
        .await?;
    assert_eq!(st, StatusCode::OK, "{k}");
    assert_eq!(k["party_mismatches"], json!([]), "{k}");
    assert_eq!(k["opening_balance"], "-167000");
    Ok(())
}

#[sqlx::test]
async fn treasury_opening_in_an(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let d = depot(&c, &admin).await?;
    let (_, accounts) = c
        .call(Method::GET, "/treasury/accounts", &admin, None)
        .await?;
    let safe = accounts
        .as_array()
        .and_then(|a| a.iter().find(|x| x["depot_id"] == json!(d)))
        .map(id_of)
        .ok_or("coffre")??;
    let (st, v) = c
        .call(
            Method::POST,
            &format!("/treasury/accounts/{safe}/entries"),
            &admin,
            Some(json!({"idempotency_key": "opening-0001", "kind": "opening", "amount": "250000"})),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    let j = journal(&c, &admin, None).await?;
    let an = an_entries(&j);
    assert_eq!(an.len(), 1, "{j}");
    let id = an[0]["source_id"].as_str().unwrap_or_default();
    assert_eq!(an[0]["source_type"], "treasury");
    assert_eq!(
        entry_lines(&j, "treasury", id),
        vec![
            row("4719", None, "0", "250000"),
            row("571201", None, "250000", "0"),
        ]
    );
    Ok(())
}

#[sqlx::test]
async fn an_entry_in_import_month(db: PgPool) -> R {
    let c = Ctx::new(db.clone())?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let d = depot(&c, &admin).await?;
    let [cu, _, _] = full_import(&c, &admin, d).await?;
    shift_to_previous_month(&db).await?;
    let prev = month(&db, -1).await?;
    // Le mois courant ne porte plus la reprise.
    assert!(an_entries(&journal(&c, &admin, None).await?).is_empty());
    let (st, v) = c
        .call(
            Method::POST,
            &format!("/accounting/periods/{prev}/close"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    let j = journal(&c, &admin, Some(&prev)).await?;
    assert_eq!(j["provisional"], false);
    let an = an_entries(&j);
    let numbers: Vec<&str> = an.iter().filter_map(|e| e["number"].as_str()).collect();
    let year = &prev[..4];
    assert_eq!(numbers.len(), 3, "{j}");
    assert_eq!(numbers[0], format!("AN-{year}-000001"));
    assert_eq!(j["entries"][0]["journal"], "AN");
    assert_eq!(j["entries"][0]["source_id"], cu);
    Ok(())
}
