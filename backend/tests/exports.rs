//! Exports PDF / Excel des rapports.
mod common;

use axum::http::{Method, StatusCode, header};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn sales_and_stock_exports(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (staff_id, staff) = c.user("vendeur", Role::Staff).await?;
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
        .call(
            Method::POST,
            "/products",
            &admin,
            Some(json!({
                "sku": "BIE", "name": "Bière Pression Été",
                "base_unit": {"name": "bouteille", "price_retail": "650"}
            })),
        )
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
                       "lines": [{"packaging_id": pk, "quantity": 50, "unit_cost": "400"}]})),
    )
    .await?;
    c.call(
        Method::POST,
        &format!("/depots/{depot}/cash-sessions"),
        &admin,
        Some(json!({"opening_float": "0"})),
    )
    .await?;
    let (st, v) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/sales"),
            &admin,
            Some(json!({"customer_id": common::WALK_IN,
                "idempotency_key": "vente-000001",
                "lines": [{"packaging_id": pk, "quantity": 2}],
                "payments": [{"method": "cash", "amount": "1300"}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{v}");

    let sales = format!("/depots/{depot}/reports/sales/export");
    for (group, fmt, magic, ct) in [
        ("day", "xlsx", &b"PK"[..], "spreadsheetml"),
        ("product", "pdf", &b"%PDF"[..], "application/pdf"),
        ("seller", "pdf", &b"%PDF"[..], "application/pdf"),
    ] {
        let (st, h, body) = c
            .raw(&format!("{sales}?format={fmt}&group_by={group}"), &admin)
            .await?;
        assert_eq!(st, StatusCode::OK, "{group}/{fmt}");
        assert!(body.starts_with(magic), "{group}/{fmt} signature");
        let ctype = h
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default();
        assert!(ctype.contains(ct), "{ctype}");
        let disp = h
            .get(header::CONTENT_DISPOSITION)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default();
        assert!(
            disp.starts_with("attachment; filename=\"ventes-D1-")
                && disp.ends_with(&format!(".{fmt}\"")),
            "{disp}"
        );
    }
    let stock = format!("/depots/{depot}/reports/stock/export");
    for q in ["format=xlsx", "format=pdf&low_only=true"] {
        let (st, _, body) = c.raw(&format!("{stock}?{q}"), &admin).await?;
        assert_eq!(st, StatusCode::OK, "{q}");
        assert!(body.len() > 100, "{q}");
    }

    // Erreurs : JSON uniforme.
    let (st, e) = c
        .call(
            Method::GET,
            &format!("{sales}?format=csv&group_by=day"),
            &admin,
            None,
        )
        .await?;
    assert_eq!(
        (st, e["error"]["code"].as_str()),
        (StatusCode::BAD_REQUEST, Some("BAD_REQUEST"))
    );
    let (st, _) = c
        .call(Method::GET, &format!("{stock}?format=pdf"), &staff, None)
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN, "Staff");
    let (st, _) = c
        .call(
            Method::GET,
            &format!("{sales}?format=pdf&group_by=day"),
            &staff,
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN, "Staff");
    Ok(())
}

/// Les exports PDF (ventes, stock) mentionnent la devise courante de l'installation.
#[sqlx::test]
async fn exports_mention_currency(db: PgPool) -> R {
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
    let sales = format!("/depots/{depot}/reports/sales/export?format=pdf&group_by=day");
    let stock = format!("/depots/{depot}/reports/stock/export?format=pdf");
    for path in [&sales, &stock] {
        let (st, _, body) = c.raw(path, &admin).await?;
        assert_eq!(st, StatusCode::OK, "{path}");
        assert!(
            common::pdf_text(&body).contains("Montants en FCFA."),
            "{path}"
        );
    }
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
    for path in [&sales, &stock] {
        let (_, _, body) = c.raw(path, &admin).await?;
        let text = common::pdf_text(&body);
        assert!(text.contains("Montants en GNF."), "{path}");
        assert!(!text.contains("Montants en FCFA."), "{path}");
        assert!(text.contains("(GNF)"), "devise dans les en-têtes : {path}");
        assert!(!text.contains("(FCFA)"), "{path}");
        assert!(!text.contains("..."), "aucun texte tronqué : {path} {text}");
    }
    Ok(())
}
