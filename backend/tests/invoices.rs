//! Factures : émission depuis une vente, numérotation continue, contenu figé, PDF, droits.
mod common;

use axum::http::{Method, StatusCode, header};
use chrono::Utc;
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::{Value, json};
use sqlx::PgPool;

fn sale(key: &str, pk: &str, n: i64, customer: Option<&str>, method: &str, amount: &str) -> Value {
    let mut s = json!({"customer_id": common::WALK_IN, "idempotency_key": key, "lines": [{"packaging_id": pk, "quantity": n}],
                       "payments": [{"method": method, "amount": amount}]});
    if let Some(c) = customer {
        s["customer_id"] = json!(c);
    }
    s
}

#[sqlx::test]
async fn invoices_are_numbered_frozen_and_printable(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, other) = c.user("chef", Role::Superuser).await?;
    let (_, d) = c
        .call(
            Method::POST,
            "/depots",
            &admin,
            Some(json!({"code": "D1", "name": "Central", "address": "Rue 12", "phone": "0102"})),
        )
        .await?;
    let depot = id_of(&d)?;
    let (_, p) = c
        .call(Method::POST, "/products", &admin, Some(json!({
            "sku": "SOD", "name": "Soda", "base_unit": {"name": "bouteille", "price_retail": "650"}
        })))
        .await?;
    let pk = p["packagings"][0]["id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    c.call(
        Method::POST,
        &format!("/depots/{depot}/stock/adjustments"),
        &admin,
        Some(json!({"idempotency_key": "stock-init-01", "reason": "init",
                    "lines": [{"packaging_id": pk, "quantity": 100, "unit_cost": "400"}]})),
    )
    .await?;
    c.call(
        Method::POST,
        &format!("/depots/{depot}/cash-sessions"),
        &admin,
        Some(json!({"opening_float": "0"})),
    )
    .await?;
    let (_, cu) = c
        .call(Method::POST, "/customers", &admin, Some(json!({"phone": "0600000000", "code": "C1", "name": "Bar du Port", "credit_limit": "10000", "address": "Quai 3"})))
        .await?;
    let customer = id_of(&cu)?.to_string();
    let sales = format!("/depots/{depot}/sales");
    let (_, s1) = c
        .call(
            Method::POST,
            &sales,
            &admin,
            Some(sale(
                "vente-000001",
                &pk,
                4,
                Some(&customer),
                "credit",
                "2600",
            )),
        )
        .await?;
    let (_, s2) = c
        .call(
            Method::POST,
            &sales,
            &admin,
            Some(sale("vente-000002", &pk, 2, None, "cash", "1500")),
        )
        .await?;
    let (_, s3) = c
        .call(
            Method::POST,
            &sales,
            &admin,
            Some(sale("vente-000003", &pk, 1, None, "cash", "650")),
        )
        .await?;
    let inv = |s: &Value| -> R<String> { Ok(format!("/sales/{}/invoice", id_of(s)?)) };
    let year = Utc::now().format("%Y");

    // Superuser sans accès au dépôt : 404 ; vente anonyme sans client : 400.
    let (st, _) = c
        .call(Method::POST, &inv(&s1)?, &other, Some(json!({})))
        .await?;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (st, _) = c
        .call(Method::POST, &inv(&s2)?, &admin, Some(json!({})))
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "client requis");

    let (st, f1) = c
        .call(Method::POST, &inv(&s1)?, &admin, Some(json!({})))
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{f1}");
    assert_eq!(
        f1["number"].as_str().map(String::from),
        Some(format!("D1-F{year}-000001"))
    );
    assert_eq!(
        (
            f1["buyer"]["name"].as_str(),
            f1["seller"]["address"].as_str(),
            f1["credit_total"].as_str()
        ),
        (Some("Bar du Port"), Some("Rue 12"), Some("2600"))
    );
    assert_eq!(f1["lines"][0]["product_name"].as_str(), Some("Soda"));
    let (st, again) = c
        .call(Method::POST, &inv(&s1)?, &admin, Some(json!({})))
        .await?;
    assert_eq!(
        (st, &again["id"]),
        (StatusCode::OK, &f1["id"]),
        "une facture par vente"
    );

    // Vente anonyme facturée à un client ; numéro suivant, sans trou.
    let (st, f2) = c
        .call(
            Method::POST,
            &inv(&s2)?,
            &admin,
            Some(json!({"customer_id": customer})),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{f2}");
    assert_eq!(
        f2["number"].as_str().map(String::from),
        Some(format!("D1-F{year}-000002"))
    );

    // Instantané figé : renommer le client ne change pas la facture ; la base refuse toute modification.
    c.call(
        Method::PATCH,
        &format!("/customers/{customer}"),
        &admin,
        Some(json!({"name": "Nouveau nom"})),
    )
    .await?;
    let (_, f) = c
        .call(
            Method::GET,
            &format!("/invoices/{}", id_of(&f1)?),
            &admin,
            None,
        )
        .await?;
    assert_eq!(f["buyer"]["name"].as_str(), Some("Bar du Port"));
    let blocked = sqlx::query("UPDATE invoices SET total = 0 WHERE id = $1")
        .bind(id_of(&f1)?)
        .execute(&c.db)
        .await;
    assert!(blocked.is_err(), "facture immuable");

    // Vente facturée : annulation refusée ; vente annulée : facture refusée.
    let (st, _) = c
        .call(
            Method::POST,
            &format!("/sales/{}/cancel", id_of(&s1)?),
            &admin,
            Some(json!({"reason": "erreur"})),
        )
        .await?;
    assert_eq!(st, StatusCode::CONFLICT);
    c.call(
        Method::POST,
        &format!("/sales/{}/cancel", id_of(&s3)?),
        &admin,
        Some(json!({"reason": "erreur"})),
    )
    .await?;
    let (st, _) = c
        .call(
            Method::POST,
            &inv(&s3)?,
            &admin,
            Some(json!({"customer_id": customer})),
        )
        .await?;
    assert_eq!(st, StatusCode::CONFLICT);

    // Détail de vente lié, liste, PDF, audit.
    let (_, sd) = c
        .call(
            Method::GET,
            &format!("/sales/{}", id_of(&s1)?),
            &admin,
            None,
        )
        .await?;
    assert_eq!(sd["invoice_number"], f1["number"]);
    let (_, list) = c
        .call(
            Method::GET,
            &format!("/depots/{depot}/invoices?q=000002"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(list["items"].as_array().map(Vec::len), Some(1));
    let (st, h, body) = c
        .raw(&format!("/invoices/{}/pdf", id_of(&f1)?), &admin)
        .await?;
    assert_eq!(st, StatusCode::OK);
    assert!(body.starts_with(b"%PDF"));
    let disp = h
        .get(header::CONTENT_DISPOSITION)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    assert!(
        disp.contains(&format!("facture-D1-F{year}-000001.pdf")),
        "{disp}"
    );
    let (st, _, _) = c
        .raw(&format!("/invoices/{}/pdf", id_of(&f1)?), &other)
        .await?;
    assert_eq!(st, StatusCode::NOT_FOUND);
    assert_eq!(
        c.audit_actions()
            .await?
            .iter()
            .filter(|a| *a == "invoice.issue")
            .count(),
        2
    );
    Ok(())
}

#[sqlx::test]
async fn returns_on_invoiced_sales_issue_frozen_credit_notes(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, other) = c.user("chef", Role::Superuser).await?;
    let (_, d) = c
        .call(
            Method::POST,
            "/depots",
            &admin,
            Some(json!({"code": "D1", "name": "Central"})),
        )
        .await?;
    let depot = id_of(&d)?;
    let (_, p) = c
        .call(Method::POST, "/products", &admin, Some(json!({
            "sku": "SOD", "name": "Soda", "base_unit": {"name": "bouteille", "price_retail": "1000"}
        })))
        .await?;
    let pk = p["packagings"][0]["id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    c.call(
        Method::POST,
        &format!("/depots/{depot}/stock/adjustments"),
        &admin,
        Some(json!({"idempotency_key": "stock-init-01", "reason": "init",
                    "lines": [{"packaging_id": pk, "quantity": 100, "unit_cost": "400"}]})),
    )
    .await?;
    c.fund_safe(depot, "1000000").await?;
    c.call(
        Method::POST,
        &format!("/depots/{depot}/cash-sessions"),
        &admin,
        Some(json!({"opening_float": "5000"})),
    )
    .await?;
    let (_, cu) = c
        .call(
            Method::POST,
            "/customers",
            &admin,
            Some(json!({"phone": "0600000000", "code": "C1", "name": "Bar du Port", "credit_limit": "10000"})),
        )
        .await?;
    let customer = id_of(&cu)?.to_string();
    let sales = format!("/depots/{depot}/sales");
    let (_, s1) = c
        .call(
            Method::POST,
            &sales,
            &admin,
            Some(sale(
                "vente-000001",
                &pk,
                3,
                Some(&customer),
                "credit",
                "3000",
            )),
        )
        .await?;
    let (_, s2) = c
        .call(
            Method::POST,
            &sales,
            &admin,
            Some(sale("vente-000002", &pk, 1, None, "cash", "1000")),
        )
        .await?;
    let (_, f1) = c
        .call(
            Method::POST,
            &format!("/sales/{}/invoice", id_of(&s1)?),
            &admin,
            Some(json!({})),
        )
        .await?;
    let line = s1["lines"][0]["id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let ret = |key: &str, line: &str, method: &str| {
        json!({"idempotency_key": key, "reason": "casse", "refund_method": method,
               "lines": [{"sale_line_id": line, "quantity": 1}]})
    };
    let year = Utc::now().format("%Y");

    // Retour sur vente facturée : avoir émis dans la même transaction.
    let path = format!("/sales/{}/returns", id_of(&s1)?);
    let (st, r1) = c
        .call(
            Method::POST,
            &path,
            &admin,
            Some(ret("retour-000001", &line, "credit")),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{r1}");
    assert_eq!(
        r1["credit_note_number"].as_str().map(String::from),
        Some(format!("D1-AV{year}-000001"))
    );
    let av1 = r1["credit_note_id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let (_, a) = c
        .call(Method::GET, &format!("/credit-notes/{av1}"), &admin, None)
        .await?;
    assert_eq!(
        (
            a["invoice_number"].as_str(),
            a["buyer"]["name"].as_str(),
            a["total"].as_str(),
            a["refund_method"].as_str()
        ),
        (
            f1["number"].as_str(),
            Some("Bar du Port"),
            Some("1000"),
            Some("credit")
        )
    );
    assert_eq!(
        (
            a["lines"][0]["product_name"].as_str(),
            a["lines"][0]["quantity"].as_i64(),
            a["lines"][0]["unit_price"].as_str(),
            a["lines"][0]["amount"].as_str()
        ),
        (Some("Soda"), Some(1), Some("1000"), Some("1000"))
    );

    // Rejeu idempotent : pas de second avoir ; second retour → numéro suivant.
    let (_, again) = c
        .call(
            Method::POST,
            &path,
            &admin,
            Some(ret("retour-000001", &line, "credit")),
        )
        .await?;
    assert_eq!(again["credit_note_id"], r1["credit_note_id"]);
    let (_, r2) = c
        .call(
            Method::POST,
            &path,
            &admin,
            Some(ret("retour-000002", &line, "cash")),
        )
        .await?;
    assert_eq!(
        r2["credit_note_number"].as_str().map(String::from),
        Some(format!("D1-AV{year}-000002"))
    );

    // Vente non facturée : pas d'avoir.
    let line2 = s2["lines"][0]["id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let (st, r3) = c
        .call(
            Method::POST,
            &format!("/sales/{}/returns", id_of(&s2)?),
            &admin,
            Some(ret("retour-000003", &line2, "cash")),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{r3}");
    assert!(r3["credit_note_id"].is_null());

    // Facture : avoirs liés ; liste, filtre, PDF, immuabilité, droits, audit.
    let (_, f) = c
        .call(
            Method::GET,
            &format!("/invoices/{}", id_of(&f1)?),
            &admin,
            None,
        )
        .await?;
    assert_eq!(f["credit_notes"].as_array().map(Vec::len), Some(2));
    let (_, list) = c
        .call(
            Method::GET,
            &format!("/depots/{depot}/credit-notes?q=AV{year}-000002"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(list["items"].as_array().map(Vec::len), Some(1));
    let (st, h, body) = c.raw(&format!("/credit-notes/{av1}/pdf"), &admin).await?;
    assert_eq!(st, StatusCode::OK);
    assert!(body.starts_with(b"%PDF"));
    let disp = h
        .get(header::CONTENT_DISPOSITION)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    assert!(
        disp.contains(&format!("avoir-D1-AV{year}-000001.pdf")),
        "{disp}"
    );
    let blocked = sqlx::query("UPDATE credit_notes SET total = 0 WHERE id = $1::uuid")
        .bind(&av1)
        .execute(&c.db)
        .await;
    assert!(blocked.is_err(), "avoir immuable");
    let (st, _) = c
        .call(Method::GET, &format!("/credit-notes/{av1}"), &other, None)
        .await?;
    assert_eq!(st, StatusCode::NOT_FOUND);
    assert_eq!(
        c.audit_actions()
            .await?
            .iter()
            .filter(|a| *a == "credit_note.issue")
            .count(),
        2
    );
    Ok(())
}

/// La devise est figée à l'émission : changer la devise de l'installation ne modifie ni la
/// facture ni l'avoir déjà émis ; les nouveaux documents prennent la nouvelle devise.
#[sqlx::test]
async fn invoice_and_credit_note_keep_issue_currency(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, d) = c
        .call(
            Method::POST,
            "/depots",
            &admin,
            Some(json!({"code": "D1", "name": "Central"})),
        )
        .await?;
    let depot = id_of(&d)?;
    let (_, p) = c
        .call(Method::POST, "/products", &admin, Some(json!({
            "sku": "SOD", "name": "Soda", "base_unit": {"name": "bouteille", "price_retail": "650"}
        })))
        .await?;
    let pk = p["packagings"][0]["id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    c.call(
        Method::POST,
        &format!("/depots/{depot}/stock/adjustments"),
        &admin,
        Some(json!({"idempotency_key": "stock-init-01", "reason": "init",
                    "lines": [{"packaging_id": pk, "quantity": 10, "unit_cost": "400"}]})),
    )
    .await?;
    c.call(
        Method::POST,
        &format!("/depots/{depot}/cash-sessions"),
        &admin,
        Some(json!({"opening_float": "0"})),
    )
    .await?;
    let (_, cu) = c
        .call(
            Method::POST,
            "/customers",
            &admin,
            Some(json!({"phone": "0600000000", "code": "C1", "name": "Bar", "credit_limit": "10000"})),
        )
        .await?;
    let customer = id_of(&cu)?.to_string();
    let sales = format!("/depots/{depot}/sales");
    let (_, s1) = c
        .call(
            Method::POST,
            &sales,
            &admin,
            Some(sale(
                "vente-cur-01",
                &pk,
                2,
                Some(&customer),
                "cash",
                "1300",
            )),
        )
        .await?;
    let (st, f1) = c
        .call(
            Method::POST,
            &format!("/sales/{}/invoice", id_of(&s1)?),
            &admin,
            Some(json!({})),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{f1}");
    assert_eq!(f1["currency_code"], "XOF");
    assert_eq!(f1["currency_label"], "FCFA");

    let (st, _) = c
        .call(
            Method::PUT,
            "/settings/currency",
            &admin,
            Some(json!({
                "code": "GNF", "label": "GNF", "decimals": 0, "denominations": ["20000", "1"]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::OK);

    let (_, f1) = c
        .call(
            Method::GET,
            &format!("/invoices/{}", id_of(&f1)?),
            &admin,
            None,
        )
        .await?;
    assert_eq!(f1["currency_label"], "FCFA");
    let (_, s2) = c
        .call(
            Method::POST,
            &sales,
            &admin,
            Some(sale("vente-cur-02", &pk, 1, Some(&customer), "cash", "650")),
        )
        .await?;
    let (_, f2) = c
        .call(
            Method::POST,
            &format!("/sales/{}/invoice", id_of(&s2)?),
            &admin,
            Some(json!({})),
        )
        .await?;
    assert_eq!(f2["currency_code"], "GNF");
    assert_eq!(f2["currency_label"], "GNF");

    // Avoir émis après le changement : devise courante (GNF) figée.
    let line = s1["lines"][0]["id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let (st, r) = c
        .call(
            Method::POST,
            &format!("/sales/{}/returns", id_of(&s1)?),
            &admin,
            Some(json!({
                "idempotency_key": "retour-cur-01", "reason": "casse", "refund_method": "cash",
                "lines": [{"sale_line_id": line, "quantity": 1}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{r}");
    let av = r["credit_note_id"].as_str().ok_or("avoir")?;
    let (_, cn) = c
        .call(Method::GET, &format!("/credit-notes/{av}"), &admin, None)
        .await?;
    assert_eq!(cn["currency_code"], "GNF");
    assert_eq!(cn["currency_label"], "GNF");
    Ok(())
}

/// PDF : la mention de devise est celle de l'émission (facture FCFA réimprimée après passage
/// au GNF), les nouveaux documents (facture, avoir) portent la nouvelle devise.
#[sqlx::test]
async fn invoice_pdf_keeps_issue_currency(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (depot, pk, customer) = invoice_shop(&c, &admin).await?;
    let sales = format!("/depots/{depot}/sales");
    let invoice = |sale: Value| {
        let c = &c;
        let admin = admin.clone();
        async move {
            let (_, f) = c
                .call(
                    Method::POST,
                    &format!("/sales/{}/invoice", id_of(&sale)?),
                    &admin,
                    Some(json!({})),
                )
                .await?;
            R::<Value>::Ok(f)
        }
    };
    let pdf_text = |path: String| {
        let c = &c;
        let admin = admin.clone();
        async move {
            let (st, _, body) = c.raw(&path, &admin).await?;
            assert_eq!(st, StatusCode::OK);
            R::<String>::Ok(common::pdf_text(&body))
        }
    };
    let (_, s1) = c
        .call(
            Method::POST,
            &sales,
            &admin,
            Some(sale("vente-pdf-01", &pk, 1, Some(&customer), "cash", "650")),
        )
        .await?;
    let f1 = invoice(s1).await?;
    c.call(
        Method::PUT,
        "/settings/currency",
        &admin,
        Some(json!({
            "code": "GNF", "label": "GNF", "decimals": 0, "denominations": ["20000", "1"]
        })),
    )
    .await?;
    let (_, s2) = c
        .call(
            Method::POST,
            &sales,
            &admin,
            Some(sale(
                "vente-pdf-02",
                &pk,
                2,
                Some(&customer),
                "cash",
                "1300",
            )),
        )
        .await?;
    let line = s2["lines"][0]["id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let f2 = invoice(s2.clone()).await?;

    let t1 = pdf_text(format!("/invoices/{}/pdf", id_of(&f1)?)).await?;
    assert!(t1.contains("Montants en FCFA."), "facture 1");
    assert!(!t1.contains("Montants en GNF."), "facture 1");
    for h in ["Prix unitaire (FCFA)", "Montant (FCFA)"] {
        assert!(t1.contains(h), "en-tête {h} complet : {t1}");
    }
    let t2 = pdf_text(format!("/invoices/{}/pdf", id_of(&f2)?)).await?;
    assert!(t2.contains("Montants en GNF."), "facture 2");
    assert!(t2.contains("Prix unitaire (GNF)"), "{t2}");

    let (st, r) = c
        .call(
            Method::POST,
            &format!("/sales/{}/returns", id_of(&s2)?),
            &admin,
            Some(json!({
                "idempotency_key": "retour-pdf-01", "reason": "casse", "refund_method": "cash",
                "lines": [{"sale_line_id": line, "quantity": 1}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{r}");
    let av = r["credit_note_id"].as_str().ok_or("avoir")?;
    let t3 = pdf_text(format!("/credit-notes/{av}/pdf")).await?;
    assert!(t3.contains("Montants en GNF."), "avoir");
    for h in ["Prix unitaire (GNF)", "Montant (GNF)"] {
        assert!(t3.contains(h), "en-tête {h} complet : {t3}");
    }
    Ok(())
}

/// Dépôt D1, soda 650 (10 en stock), caisse ouverte, client C1.
async fn invoice_shop(c: &Ctx, admin: &str) -> R<(uuid::Uuid, String, String)> {
    let (_, d) = c
        .call(
            Method::POST,
            "/depots",
            admin,
            Some(json!({"code": "D1", "name": "Central"})),
        )
        .await?;
    let depot = id_of(&d)?;
    let (_, p) = c
        .call(Method::POST, "/products", admin, Some(json!({
            "sku": "SOD", "name": "Soda", "base_unit": {"name": "bouteille", "price_retail": "650"}
        })))
        .await?;
    let pk = p["packagings"][0]["id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    c.call(
        Method::POST,
        &format!("/depots/{depot}/stock/adjustments"),
        admin,
        Some(json!({"idempotency_key": "stock-init-01", "reason": "init",
                    "lines": [{"packaging_id": pk, "quantity": 10, "unit_cost": "400"}]})),
    )
    .await?;
    c.call(
        Method::POST,
        &format!("/depots/{depot}/cash-sessions"),
        admin,
        Some(json!({"opening_float": "0"})),
    )
    .await?;
    let (_, cu) = c
        .call(
            Method::POST,
            "/customers",
            admin,
            Some(json!({"phone": "0600000000", "code": "C1", "name": "Bar", "credit_limit": "10000"})),
        )
        .await?;
    Ok((depot, pk, id_of(&cu)?.to_string()))
}
