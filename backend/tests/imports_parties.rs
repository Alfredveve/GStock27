//! Reprise des données : clients et fournisseurs avec soldes d'ouverture.
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const CSV: &str = "text/csv";

async fn setup(c: &Ctx) -> R<(String, Uuid)> {
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (st, d) = c
        .call(
            Method::POST,
            "/depots",
            &admin,
            Some(json!({"code": "D1", "name": "Central"})),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{d}");
    Ok((admin, id_of(&d)?))
}

fn customers_file(lines: &[&str]) -> Vec<u8> {
    let mut s = String::from("Code;Nom;Téléphone;Adresse;Plafond de crédit;Solde dû\n");
    for l in lines {
        s.push_str(l);
        s.push('\n');
    }
    s.into_bytes()
}

fn suppliers_file(lines: &[&str]) -> Vec<u8> {
    let mut s = String::from("Code,Nom,Téléphone,Adresse,Solde dû\n");
    for l in lines {
        s.push_str(l);
        s.push('\n');
    }
    s.into_bytes()
}

async fn find(c: &Ctx, token: &str, path: &str, code: &str) -> R<Value> {
    let (st, v) = c
        .call(Method::GET, &format!("{path}?search={code}"), token, None)
        .await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    v["items"]
        .as_array()
        .and_then(|a| a.iter().find(|x| x["code"] == code).cloned())
        .ok_or_else(|| format!("{code} introuvable").into())
}

#[sqlx::test]
async fn customers_with_opening_balance(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (admin, depot) = setup(&c).await?;
    let file = customers_file(&[
        "C001;Maquis Le Palmier;0700;Abidjan;50000;15000",
        "C002;Bar X;;;;-2000,5",
        "C003;Sans solde;;;;",
    ]);
    let uri = format!("/imports/customers?mode=check&depot_id={depot}");
    let (st, v) = c.upload(&uri, &admin, CSV, file.clone()).await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["valid"], true, "{v}");
    assert_eq!(v["summary"]["created"], 3);
    assert_eq!(v["summary"]["customer_balance"], "12999.5");
    let uri = format!("/imports/customers?mode=apply&depot_id={depot}&idempotency_key=import-c1");
    let (st, v) = c.upload(&uri, &admin, CSV, file).await?;
    assert_eq!(st, StatusCode::OK, "{v}");

    let c1 = find(&c, &admin, "/customers", "C001").await?;
    assert_eq!(c1["balance"], "15000");
    assert_eq!(c1["credit_limit"], "50000");
    assert_eq!(c1["phone"], "0700");
    let c2 = find(&c, &admin, "/customers", "C002").await?;
    assert_eq!(c2["balance"], "-2000.5");
    let c3 = find(&c, &admin, "/customers", "C003").await?;
    assert_eq!(c3["balance"], "0");

    let (st, l) = c
        .call(
            Method::GET,
            &format!("/customers/{}/ledger", c1["id"].as_str().unwrap_or("")),
            &admin,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{l}");
    let items = l["items"].as_array().cloned().unwrap_or_default();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["entry_type"], "opening");
    assert_eq!(items[0]["amount"], "15000");
    assert!(
        c.audit_actions()
            .await?
            .contains(&"import.customers".to_string())
    );
    Ok(())
}

#[sqlx::test]
async fn suppliers_with_opening_balance(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (admin, depot) = setup(&c).await?;
    let file = suppliers_file(&["F001,Brasserie,,,30000", "F002,Grossiste,,,\"-1500,25\""]);
    let uri = format!("/imports/suppliers?mode=apply&depot_id={depot}&idempotency_key=import-s1");
    let (st, v) = c.upload(&uri, &admin, CSV, file).await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["summary"]["supplier_balance"], "28499.75");
    let f1 = find(&c, &admin, "/suppliers", "F001").await?;
    assert_eq!(f1["balance"], "30000");
    let f2 = find(&c, &admin, "/suppliers", "F002").await?;
    assert_eq!(f2["balance"], "-1500.25");
    let (st, l) = c
        .call(
            Method::GET,
            &format!("/suppliers/{}/ledger", f1["id"].as_str().unwrap_or("")),
            &admin,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{l}");
    assert_eq!(l["items"][0]["entry_type"], "opening");
    Ok(())
}

#[sqlx::test]
async fn apply_twice_rejected(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (admin, depot) = setup(&c).await?;
    let file = customers_file(&["C001;Maquis;;;;15000"]);
    let uri = format!("/imports/customers?mode=apply&depot_id={depot}&idempotency_key=import-c1");
    let (st, _) = c.upload(&uri, &admin, CSV, file.clone()).await?;
    assert_eq!(st, StatusCode::OK);
    let uri = format!("/imports/customers?mode=apply&depot_id={depot}&idempotency_key=import-c2");
    let (st, v) = c.upload(&uri, &admin, CSV, file).await?;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert_eq!(v["errors"][0]["code"], "OPENING_ALREADY_SET");
    assert_eq!(v["errors"][0]["line"], 2);
    assert_eq!(
        find(&c, &admin, "/customers", "C001").await?["balance"],
        "15000"
    );
    Ok(())
}

#[sqlx::test]
async fn reserved_and_duplicate_codes(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (admin, depot) = setup(&c).await?;
    let file = customers_file(&["comptoir;Anonyme;;;;", "C1;A;;;;", "c1;B;;;;"]);
    let uri = format!("/imports/customers?mode=check&depot_id={depot}");
    let (st, v) = c.upload(&uri, &admin, CSV, file).await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    let codes: Vec<&str> = v["errors"]
        .as_array()
        .map(|a| a.iter().filter_map(|e| e["code"].as_str()).collect())
        .unwrap_or_default();
    assert_eq!(codes, vec!["RESERVED_CODE", "DUPLICATE_CODE"]);
    Ok(())
}

#[sqlx::test]
async fn depot_required(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (admin, _) = setup(&c).await?;
    let (st, v) = c
        .upload(
            "/imports/customers?mode=check",
            &admin,
            CSV,
            customers_file(&["C1;A;;;;"]),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "{v}");
    Ok(())
}

#[sqlx::test]
async fn existing_customer_updated_without_balance(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (admin, depot) = setup(&c).await?;
    let (st, v) = c
        .call(
            Method::POST,
            "/customers",
            &admin,
            Some(json!({"code": "C1", "name": "Ancien nom", "phone": "0101"})),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    let uri = format!("/imports/customers?mode=apply&depot_id={depot}&idempotency_key=import-c1");
    let (st, v) = c
        .upload(
            &uri,
            &admin,
            CSV,
            customers_file(&["c1;Nouveau nom;;Yopougon;1000;"]),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["summary"]["updated"], 1);
    assert_eq!(v["summary"]["created"], 0);
    let c1 = find(&c, &admin, "/customers", "C1").await?;
    assert_eq!(c1["name"], "Nouveau nom");
    assert_eq!(c1["phone"], "0101");
    assert_eq!(c1["address"], "Yopougon");
    assert_eq!(c1["credit_limit"], "1000");
    assert_eq!(c1["balance"], "0");
    Ok(())
}
