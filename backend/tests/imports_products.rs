//! Reprise des données : socle d'import (contrôle, application, idempotence, modèles) et
//! type `products`.
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R};
use gstock27_backend::models::user::Role;
use serde_json::Value;
use sqlx::PgPool;

const CSV: &str = "text/csv";
const HEADER: &str = "SKU;Nom du produit;Catégorie;Type;Alcoolisé;Conditionnement;\
Unités par conditionnement;Code-barres;Prix détail;Prix gros;Vendable;Achetable;Emballages\r\n";

fn file(lines: &[&str]) -> Vec<u8> {
    let mut s = String::from("\u{FEFF}");
    s.push_str(HEADER);
    for l in lines {
        s.push_str(l);
        s.push_str("\r\n");
    }
    s.into_bytes()
}

fn base_file() -> Vec<u8> {
    file(&[
        "BIERE;Bière 65 cl;Bières;produit;oui;bouteille;1;;650;;oui;oui;",
        "BIERE;Bière 65 cl;Bières;produit;oui;casier;24;;;15 600,50;oui;oui;",
        "EAU;Eau 1,5 L;Eaux;produit;non;bouteille;1;;400;;oui;oui;",
    ])
}

async fn products(c: &Ctx, token: &str, search: &str) -> R<Vec<Value>> {
    let (st, v) = c
        .call(
            Method::GET,
            &format!("/products?search={search}"),
            token,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    Ok(v["items"].as_array().cloned().unwrap_or_default())
}

fn packaging<'a>(p: &'a Value, name: &str) -> &'a Value {
    p["packagings"]
        .as_array()
        .and_then(|a| a.iter().find(|pk| pk["name"] == name))
        .unwrap_or(&Value::Null)
}

#[sqlx::test]
async fn check_reports_without_writing(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (st, v) = c
        .upload("/imports/products?mode=check", &admin, CSV, base_file())
        .await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["valid"], true, "{v}");
    assert_eq!(v["rows"], 3);
    assert_eq!(v["summary"]["created"], 2);
    assert_eq!(v["summary"]["updated"], 0);
    assert_eq!(v["import_id"], Value::Null);
    assert_eq!(v["file_hash"].as_str().map(str::len), Some(64));
    assert!(products(&c, &admin, "BIERE").await?.is_empty());
    assert!(
        !c.audit_actions()
            .await?
            .contains(&"import.products".to_string())
    );
    Ok(())
}

#[sqlx::test]
async fn apply_creates_products(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (st, v) = c
        .upload(
            "/imports/products?mode=apply&idempotency_key=import-k1",
            &admin,
            CSV,
            base_file(),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert!(v["import_id"].is_string(), "{v}");
    let list = products(&c, &admin, "BIERE").await?;
    assert_eq!(list.len(), 1);
    let p = &list[0];
    assert_eq!(p["name"], "Bière 65 cl");
    assert_eq!(p["is_alcoholic"], true);
    let casier = packaging(p, "casier");
    assert_eq!(casier["units_per_package"], 24);
    assert_eq!(casier["price_wholesale"], "15600.5");
    assert_eq!(casier["price_retail"], Value::Null);
    assert_eq!(packaging(p, "bouteille")["is_base"], true);
    assert_eq!(products(&c, &admin, "EAU").await?.len(), 1);
    assert!(
        c.audit_actions()
            .await?
            .contains(&"import.products".to_string())
    );
    let (st, h) = c.call(Method::GET, "/imports", &admin, None).await?;
    assert_eq!(st, StatusCode::OK, "{h}");
    assert_eq!(h.as_array().map(Vec::len), Some(1));
    assert_eq!(h[0]["kind"], "products");
    assert_eq!(h[0]["row_count"], 3);
    Ok(())
}

#[sqlx::test]
async fn reimport_updates_prices(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (st, _) = c
        .upload(
            "/imports/products?mode=apply&idempotency_key=import-k1",
            &admin,
            CSV,
            base_file(),
        )
        .await?;
    assert_eq!(st, StatusCode::OK);
    let again = file(&["biere;Bière 65 cl;Bières;produit;oui;casier;24;;;16000;;;;"]);
    let (st, v) = c
        .upload(
            "/imports/products?mode=apply&idempotency_key=import-k2",
            &admin,
            CSV,
            again,
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["summary"]["updated"], 1);
    assert_eq!(v["summary"]["created"], 0);
    let list = products(&c, &admin, "BIERE").await?;
    assert_eq!(list.len(), 1);
    let casier = packaging(&list[0], "casier");
    assert_eq!(casier["price_wholesale"], "16000");
    // Prix détail absent sur un conditionnement non-unité : inchangé.
    assert_eq!(casier["price_retail"], Value::Null);
    Ok(())
}

#[sqlx::test]
async fn units_immutable(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    c.upload(
        "/imports/products?mode=apply&idempotency_key=import-k1",
        &admin,
        CSV,
        base_file(),
    )
    .await?;
    let bad = file(&[
        "BIERE;Bière 65 cl;Bières;produit;oui;casier;12;;;99;;;;",
        "BIERE;Bière 65 cl;Bières;produit;oui;pack;1;;99;;;;",
    ]);
    let (st, v) = c
        .upload("/imports/products?mode=check", &admin, CSV, bad.clone())
        .await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["valid"], false);
    let errs: Vec<(u64, String)> = v["errors"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .map(|e| {
            (
                e["line"].as_u64().unwrap_or(0),
                e["code"].as_str().unwrap_or("").to_owned(),
            )
        })
        .collect();
    assert_eq!(
        errs,
        vec![(2, "UNITS_IMMUTABLE".into()), (3, "BASE_REQUIRED".into())]
    );
    let (st, _) = c
        .upload(
            "/imports/products?mode=apply&idempotency_key=import-k2",
            &admin,
            CSV,
            bad,
        )
        .await?;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
    let casier = packaging(&products(&c, &admin, "BIERE").await?[0], "casier").clone();
    assert_eq!(casier["units_per_package"], 24);
    assert_eq!(casier["price_wholesale"], "15600.5");
    Ok(())
}

#[sqlx::test]
async fn apply_with_error_writes_nothing(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let mut lines: Vec<String> = (0..40)
        .map(|i| format!("P{i:02};Produit {i};;produit;non;unité;1;;100;;;;"))
        .collect();
    lines.push("ZZ;Dernier;;produit;non;unité;0;;100;;;;".into());
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    let (st, v) = c
        .upload(
            "/imports/products?mode=apply&idempotency_key=import-k1",
            &admin,
            CSV,
            file(&refs),
        )
        .await?;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert_eq!(v["errors"][0]["line"], 42);
    assert_eq!(v["errors"][0]["column"], "Unités par conditionnement");
    assert!(products(&c, &admin, "Produit").await?.is_empty());
    let (_, h) = c.call(Method::GET, "/imports", &admin, None).await?;
    assert_eq!(h.as_array().map(Vec::len), Some(0));
    Ok(())
}

#[sqlx::test]
async fn same_key_replays(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let uri = "/imports/products?mode=apply&idempotency_key=import-k1";
    let (st, a) = c.upload(uri, &admin, CSV, base_file()).await?;
    assert_eq!(st, StatusCode::OK, "{a}");
    let (st, b) = c.upload(uri, &admin, CSV, base_file()).await?;
    assert_eq!(st, StatusCode::OK, "{b}");
    assert_eq!(a["import_id"], b["import_id"]);
    let other = file(&["X1;Autre;;produit;non;unité;1;;5;;;;"]);
    let (st, v) = c.upload(uri, &admin, CSV, other).await?;
    assert_eq!(st, StatusCode::CONFLICT, "{v}");
    let (_, h) = c.call(Method::GET, "/imports", &admin, None).await?;
    assert_eq!(h.as_array().map(Vec::len), Some(1));
    Ok(())
}

#[sqlx::test]
async fn admin_only(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, sup) = c.user("sup", Role::Superuser).await?;
    let (st, _) = c
        .upload("/imports/products?mode=check", &sup, CSV, base_file())
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, v) = c
        .upload(
            "/imports/products?mode=check",
            &admin,
            "application/json",
            b"{}".to_vec(),
        )
        .await?;
    assert_eq!(st, StatusCode::UNSUPPORTED_MEDIA_TYPE, "{v}");
    assert_eq!(v["error"]["code"], "UNSUPPORTED_FORMAT");
    let big = vec![b'a'; 5 * 1024 * 1024 + 1];
    let (st, _) = c
        .upload("/imports/products?mode=check", &admin, CSV, big)
        .await?;
    assert_eq!(st, StatusCode::PAYLOAD_TOO_LARGE);
    let (st, _) = c
        .upload("/imports/products?mode=apply", &admin, CSV, base_file())
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "clé d'idempotence requise");
    let (st, _) = c
        .upload("/imports/inconnu?mode=check", &admin, CSV, base_file())
        .await?;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (st, _) = c.call(Method::GET, "/imports", &sup, None).await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    Ok(())
}

#[sqlx::test]
async fn template_csv_and_xlsx(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (st, headers, body) = c
        .raw("/imports/templates/products?format=csv", &admin)
        .await?;
    assert_eq!(st, StatusCode::OK);
    assert!(
        headers["content-disposition"]
            .to_str()?
            .contains("modele-products.csv")
    );
    let text = String::from_utf8(body)?;
    let first = text
        .trim_start_matches('\u{FEFF}')
        .lines()
        .next()
        .unwrap_or("");
    assert_eq!(first, HEADER.trim_end());
    // Le modèle rempli tel quel est un fichier valide.
    let (st, v) = c
        .upload(
            "/imports/products?mode=check",
            &admin,
            CSV,
            text.into_bytes(),
        )
        .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(v["valid"], true, "{v}");
    let (st, _, xlsx) = c
        .raw("/imports/templates/products?format=xlsx", &admin)
        .await?;
    assert_eq!(st, StatusCode::OK);
    assert!(xlsx.starts_with(b"PK"));
    let (st, v) = c
        .upload(
            "/imports/products?mode=check",
            &admin,
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            xlsx,
        )
        .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(v["valid"], true, "{v}");
    Ok(())
}
