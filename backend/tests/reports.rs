//! Tableau de bord et rapports de ventes.
mod common;

use std::str::FromStr;

use axum::http::{Method, StatusCode};
use chrono::{Duration, Utc};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::PgPool;

fn dec(v: &Value) -> Decimal {
    v.as_str()
        .and_then(|s| Decimal::from_str(s).ok())
        .unwrap_or(Decimal::MIN)
}

fn sale(key: &str, pk: &str, n: i64, method: &str, amount: &str) -> Value {
    json!({"customer_id": common::WALK_IN, "idempotency_key": key, "lines": [{"packaging_id": pk, "quantity": n}],
           "payments": [{"method": method, "amount": amount}]})
}

#[sqlx::test]
async fn dashboard_and_sales_report(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (staff_id, staff) = c.user("vendeur", Role::Staff).await?;
    let (_, sup) = c.user("chef", Role::Superuser).await?;
    let (_, d) = c
        .call(
            Method::POST,
            "/depots",
            &admin,
            Some(json!({"code": "D1", "name": "Central"})),
        )
        .await?;
    let depot = id_of(&d)?;
    c.call(
        Method::PATCH,
        &format!("/users/{staff_id}"),
        &admin,
        Some(json!({"depot_ids": [depot]})),
    )
    .await?;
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
    for t in [&admin, &staff] {
        let (st, _) = c
            .call(
                Method::POST,
                &format!("/depots/{depot}/cash-sessions"),
                t,
                Some(json!({"opening_float": "0"})),
            )
            .await?;
        assert_eq!(st, StatusCode::CREATED);
    }
    let sales = format!("/depots/{depot}/sales");

    // Ventes : admin 2 bouteilles (monnaie 200), vendeur 3, admin 1 annulée, crédit 4.
    let (st, _) = c
        .call(
            Method::POST,
            &sales,
            &admin,
            Some(sale("vente-000001", &pk, 2, "cash", "1500")),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED);
    c.call(
        Method::POST,
        &sales,
        &staff,
        Some(sale("vente-000002", &pk, 3, "cash", "1950")),
    )
    .await?;
    let (_, s3) = c
        .call(
            Method::POST,
            &sales,
            &admin,
            Some(sale("vente-000003", &pk, 1, "cash", "650")),
        )
        .await?;
    c.call(
        Method::POST,
        &format!("/sales/{}/cancel", id_of(&s3)?),
        &admin,
        Some(json!({"reason": "erreur"})),
    )
    .await?;
    let (_, cu) = c
        .call(
            Method::POST,
            "/customers",
            &admin,
            Some(
                json!({"phone": "0600000000", "code": "C1", "name": "Bar", "credit_limit": "5000"}),
            ),
        )
        .await?;
    let mut credit = sale("vente-000004", &pk, 4, "credit", "2600");
    credit["customer_id"] = json!(id_of(&cu)?);
    let (st, v) = c.call(Method::POST, &sales, &admin, Some(credit)).await?;
    assert_eq!(st, StatusCode::CREATED, "{v}");

    // Achat à crédit : 10 bouteilles à 400.
    let (_, su) = c
        .call(
            Method::POST,
            "/suppliers",
            &admin,
            Some(json!({"code": "F1", "name": "Brasserie"})),
        )
        .await?;
    c.call(
        Method::POST,
        &format!("/depots/{depot}/purchases"),
        &admin,
        Some(
            json!({"idempotency_key": "achat-000001", "supplier_id": id_of(&su)?,
                       "lines": [{"packaging_id": pk, "quantity": 10, "unit_cost": "400"}]}),
        ),
    )
    .await?;

    let (from, to) = (
        Utc::now() - Duration::hours(1),
        Utc::now() + Duration::hours(1),
    );
    let q = format!(
        "from={}&to={}",
        from.format("%Y-%m-%dT%H:%M:%SZ"),
        to.format("%Y-%m-%dT%H:%M:%SZ")
    );
    let dash = format!("/depots/{depot}/dashboard");
    let (st, _) = c.call(Method::GET, &dash, &staff, None).await?;
    assert_eq!(st, StatusCode::FORBIDDEN, "Staff");
    let (st, _) = c.call(Method::GET, &dash, &sup, None).await?;
    assert_eq!(st, StatusCode::FORBIDDEN, "Superuser sans accès au dépôt");

    let (st, b) = c
        .call(Method::GET, &format!("{dash}?{q}"), &admin, None)
        .await?;
    assert_eq!(st, StatusCode::OK, "{b}");
    let s = &b["sales"];
    assert_eq!(
        (s["sales_count"].as_i64(), s["cancelled_count"].as_i64()),
        (Some(3), Some(1))
    );
    assert_eq!(dec(&s["revenue"]), Decimal::from(5850));
    assert_eq!(dec(&s["cost"]), Decimal::from(3600));
    assert_eq!(dec(&s["margin"]), Decimal::from(2250));
    assert_eq!(
        dec(&s["payments"]["cash"]),
        Decimal::from(3250),
        "net de la monnaie"
    );
    assert_eq!(dec(&s["payments"]["credit"]), Decimal::from(2600));
    assert_eq!(
        (
            b["purchases"]["count"].as_i64(),
            dec(&b["purchases"]["value"])
        ),
        (Some(1), Decimal::from(4000))
    );
    assert_eq!(dec(&b["stock"]["stock_value"]), Decimal::from(40400));
    assert_eq!(
        (
            b["open_cash"]["count"].as_i64(),
            dec(&b["open_cash"]["value"])
        ),
        (Some(2), Decimal::from(3250))
    );
    assert_eq!(dec(&b["receivables"]["value"]), Decimal::from(2600));
    assert_eq!(dec(&b["payables"]["value"]), Decimal::from(4000));
    assert_eq!(b["top_products"][0]["quantity_base"].as_i64(), Some(9));
    let (st, _) = c.call(Method::GET, &dash, &admin, None).await?;
    assert_eq!(st, StatusCode::OK, "période par défaut");

    // Rapports.
    let rep = format!("/depots/{depot}/reports/sales");
    let (st, r) = c
        .call(
            Method::GET,
            &format!("{rep}?group_by=seller&{q}"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{r}");
    assert_eq!(r["rows"].as_array().map(Vec::len), Some(2));
    assert_eq!(dec(&r["rows"][0]["revenue"]), Decimal::from(3900));
    assert_eq!(r["rows"][1]["label"].as_str(), Some("vendeur"));
    assert_eq!(dec(&r["totals"]["margin"]), Decimal::from(2250));
    let (_, r) = c
        .call(
            Method::GET,
            &format!("{rep}?group_by=day&tz=Africa/Abidjan&{q}"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(r["rows"].as_array().map(Vec::len), Some(1));
    assert_eq!(r["rows"][0]["sales_count"].as_i64(), Some(3));
    let (_, r) = c
        .call(
            Method::GET,
            &format!("{rep}?group_by=product"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(r["rows"][0]["quantity_base"].as_i64(), Some(9));

    let (st, _) = c
        .call(
            Method::GET,
            &format!("{rep}?group_by=day&tz=Mars/Olympus"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "fuseau inconnu");
    let (st, _) = c
        .call(
            Method::GET,
            &format!(
                "{rep}?group_by=day&from={0}&to={0}",
                to.format("%Y-%m-%dT%H:%M:%SZ")
            ),
            &admin,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "période vide");
    // Retours sur la vente à crédit : 1 remis en stock (espèces), 1 défectueux (hors caisse).
    let line = v["lines"][0]["id"].as_str().unwrap_or_default().to_string();
    let returns = format!("/sales/{}/returns", id_of(&v)?);
    for (key, restock, method) in [
        ("retour-0001", true, "cash"),
        ("retour-0002", false, "other"),
    ] {
        let (st, b) = c
            .call(
                Method::POST,
                &returns,
                &admin,
                Some(json!({
                    "idempotency_key": key, "reason": "retour", "refund_method": method,
                    "lines": [{"sale_line_id": line, "quantity": 1, "restock": restock}]
                })),
            )
            .await?;
        assert_eq!(st, StatusCode::CREATED, "{b}");
    }
    let (_, b) = c
        .call(Method::GET, &format!("{dash}?{q}"), &admin, None)
        .await?;
    let s = &b["sales"];
    assert_eq!(
        (dec(&s["gross_revenue"]), dec(&s["revenue"])),
        (Decimal::from(5850), Decimal::from(4550)),
        "CA net des remboursements"
    );
    assert_eq!(
        (dec(&s["cost"]), dec(&s["margin"])),
        (Decimal::from(3200), Decimal::from(1350)),
        "coût net du seul article remis en stock"
    );
    assert_eq!(
        (s["returns_count"].as_i64(), dec(&s["returns_total"])),
        (Some(2), Decimal::from(1300))
    );
    assert_eq!(
        (dec(&s["refunds"]["cash"]), dec(&s["refunds"]["other"])),
        (Decimal::from(650), Decimal::from(650))
    );
    assert_eq!(
        dec(&s["payments"]["credit"]),
        Decimal::from(2600),
        "encaissements inchangés"
    );
    assert_eq!(b["top_products"][0]["quantity_base"].as_i64(), Some(7));
    assert_eq!(dec(&b["top_products"][0]["returns"]), Decimal::from(1300));
    let (_, r) = c
        .call(
            Method::GET,
            &format!("{rep}?group_by=seller&{q}"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(
        (dec(&r["rows"][0]["revenue"]), dec(&r["rows"][0]["returns"])),
        (Decimal::from(2600), Decimal::from(1300)),
        "retours imputés au vendeur d'origine"
    );
    assert_eq!(
        (dec(&r["totals"]["margin"]), dec(&r["totals"]["returns"])),
        (Decimal::from(1350), Decimal::from(1300))
    );
    let (_, r) = c
        .call(
            Method::GET,
            &format!("{rep}?group_by=day&{q}"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(
        (
            r["rows"][0]["sales_count"].as_i64(),
            dec(&r["rows"][0]["revenue"])
        ),
        (Some(3), Decimal::from(4550))
    );
    let (_, r) = c
        .call(
            Method::GET,
            &format!("{rep}?group_by=product&{q}"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(
        (
            r["rows"][0]["sales_count"].as_i64(),
            r["rows"][0]["quantity_base"].as_i64()
        ),
        (Some(3), Some(7))
    );
    assert_eq!(dec(&r["totals"]["cost"]), Decimal::from(3200));

    let (st, e) = c.call(Method::GET, &rep, &admin, None).await?;
    assert_eq!(
        (st, e["error"]["code"].as_str()),
        (StatusCode::BAD_REQUEST, Some("BAD_REQUEST")),
        "group_by requis, erreur JSON uniforme"
    );
    Ok(())
}

/// « À traiter » : instantané à zéro sur un dépôt neuf ; comptes en attente visibles par l'Admin seul.
#[sqlx::test]
async fn dashboard_todo_counts(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (sup_id, sup) = c.user("superviseur", Role::Superuser).await?;
    let (_, d) = c
        .call(
            Method::POST,
            "/depots",
            &admin,
            Some(json!({"code": "D1", "name": "Central"})),
        )
        .await?;
    let depot = id_of(&d)?;
    c.call(
        Method::PATCH,
        &format!("/users/{sup_id}"),
        &admin,
        Some(json!({"depot_ids": [depot]})),
    )
    .await?;
    let (st, _) = c
        .call(
            Method::POST,
            "/auth/register",
            "",
            Some(json!({"username": "recrue", "full_name": "Nouvelle Recrue", "password": "motdepasse1"})),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "inscription");

    let dash = format!("/depots/{depot}/dashboard");
    let (st, b) = c.call(Method::GET, &dash, &admin, None).await?;
    assert_eq!(st, StatusCode::OK, "{b}");
    let t = &b["todo"];
    assert_eq!(t["quotes_expiring"], 0, "{b}");
    assert_eq!(t["purchase_orders_open"], 0, "{b}");
    assert_eq!(t["inventories_open"], 0, "{b}");
    assert_eq!(t["password_requests"], 0, "{b}");
    assert_eq!(t["pending_accounts"], 1, "{b}");

    let (st, b) = c.call(Method::GET, &dash, &sup, None).await?;
    assert_eq!(st, StatusCode::OK, "{b}");
    assert_eq!(
        b["todo"]["pending_accounts"], 0,
        "Superuser ne voit pas les comptes : {b}"
    );
    Ok(())
}
