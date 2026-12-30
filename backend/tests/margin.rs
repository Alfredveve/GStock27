//! Seuil de marge minimale : global (`GET`/`PUT /settings/margin`, Admin) et par produit
//! (`PATCH /products/{id}`, `margin_threshold`, Admin). Validation 0 à 100 %, 4 décimales,
//! audit `settings.margin` et `product.update`.
mod common;

use axum::http::{Method, StatusCode};
use chrono::{Duration, Utc};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

fn biere() -> Value {
    json!({
        "sku": "BRA-65",
        "name": "Bière Brasserie 65cl",
        "base_unit": {"name": "bouteille", "price_retail": "650"},
        "packagings": [{"name": "casier", "units_per_package": 24}]
    })
}

#[sqlx::test]
async fn margin_defaults_to_zero_and_is_readable_by_any_user(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, staff) = c.user("vendeur", Role::Staff).await?;
    let (s, v) = c
        .call(Method::GET, "/settings/margin", &staff, None)
        .await?;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["min_margin_percent"], "0");
    Ok(())
}

#[sqlx::test]
async fn admin_sets_global_margin_and_it_is_audited(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (s, v) = c
        .call(
            Method::PUT,
            "/settings/margin",
            &admin,
            Some(json!({"min_margin_percent": "20.5"})),
        )
        .await?;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["min_margin_percent"], "20.5");

    let (_, v) = c
        .call(Method::GET, "/settings/margin", &admin, None)
        .await?;
    assert_eq!(v["min_margin_percent"], "20.5");
    assert!(
        c.audit_actions()
            .await?
            .iter()
            .any(|a| a == "settings.margin")
    );
    Ok(())
}

#[sqlx::test]
async fn put_margin_requires_admin(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, sup) = c.user("chef", Role::Superuser).await?;
    let (_, staff) = c.user("vendeur", Role::Staff).await?;
    for who in [&sup, &staff] {
        let (s, v) = c
            .call(
                Method::PUT,
                "/settings/margin",
                who,
                Some(json!({"min_margin_percent": "10"})),
            )
            .await?;
        assert_eq!(s, StatusCode::FORBIDDEN, "{v}");
    }
    let (_, v) = c.call(Method::GET, "/settings/margin", &sup, None).await?;
    assert_eq!(v["min_margin_percent"], "0", "inchangé après refus");
    Ok(())
}

#[sqlx::test]
async fn global_margin_rejects_invalid_values(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let cases = [
        ("au-dessus de 100", json!({"min_margin_percent": "100.01"})),
        ("négatif", json!({"min_margin_percent": "-1"})),
        ("5 décimales", json!({"min_margin_percent": "12.34567"})),
        ("nombre JSON", json!({"min_margin_percent": 20})),
        ("texte", json!({"min_margin_percent": "abc"})),
    ];
    for (label, body) in cases {
        let (s, v) = c
            .call(Method::PUT, "/settings/margin", &admin, Some(body))
            .await?;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{label} : {v}");
    }
    Ok(())
}

#[sqlx::test]
async fn admin_sets_product_threshold_and_null_clears_it(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, sup) = c.user("chef", Role::Superuser).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (s, p) = c
        .call(Method::POST, "/products", &sup, Some(biere()))
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{p}");
    let pid = id_of(&p)?;
    assert!(p["margin_threshold"].is_null(), "absent par défaut");
    let path = format!("/products/{pid}");

    let (s, v) = c
        .call(
            Method::PATCH,
            &path,
            &admin,
            Some(json!({"margin_threshold": "8"})),
        )
        .await?;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["margin_threshold"], "8");

    // Champ absent : seuil inchangé.
    let (s, v) = c
        .call(
            Method::PATCH,
            &path,
            &admin,
            Some(json!({"name": "Bière 65cl"})),
        )
        .await?;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["margin_threshold"], "8");

    // null : retour au seuil global.
    let (s, v) = c
        .call(
            Method::PATCH,
            &path,
            &admin,
            Some(json!({"margin_threshold": null})),
        )
        .await?;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert!(v["margin_threshold"].is_null());

    assert!(
        c.audit_actions()
            .await?
            .iter()
            .any(|a| a == "product.update")
    );
    Ok(())
}

#[sqlx::test]
async fn product_threshold_is_admin_only_and_validated(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, sup) = c.user("chef", Role::Superuser).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (_, p) = c
        .call(Method::POST, "/products", &sup, Some(biere()))
        .await?;
    let path = format!("/products/{}", id_of(&p)?);

    // Superuser peut modifier le nom mais pas le seuil.
    let (s, v) = c
        .call(
            Method::PATCH,
            &path,
            &sup,
            Some(json!({"margin_threshold": "5"})),
        )
        .await?;
    assert_eq!(s, StatusCode::FORBIDDEN, "{v}");
    let (s, _) = c
        .call(Method::PATCH, &path, &sup, Some(json!({"name": "Bière"})))
        .await?;
    assert_eq!(s, StatusCode::OK);

    // Admin : valeurs hors bornes refusées, valeur précédente conservée.
    let (s, _) = c
        .call(
            Method::PATCH,
            &path,
            &admin,
            Some(json!({"margin_threshold": "150"})),
        )
        .await?;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    let (s, v) = c.call(Method::GET, &path, &admin, None).await?;
    assert_eq!(s, StatusCode::OK);
    assert!(v["margin_threshold"].is_null(), "rien écrit : {v}");
    Ok(())
}

// ----------------------------- Ventes et achats -----------------------------

/// Dépôt, vendeur (Staff) affecté au dépôt, Bière (détail 650, casier 24) et Soda (détail 450).
/// Stock initial : 2 casiers de Bière à 12 000 (CUMP 500), 1 Soda à 500 (CUMP 500, vente à perte).
struct Shop {
    depot: Uuid,
    staff: String,
    admin: String,
    biere_id: Uuid,
    biere: String,
    biere_casier: String,
    soda: String,
}

async fn shop(c: &Ctx) -> R<Shop> {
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
    let (_, b) = c
        .call(Method::POST, "/products", &admin, Some(biere()))
        .await?;
    let (_, s) = c
        .call(
            Method::POST,
            "/products",
            &admin,
            Some(json!({
                "sku": "SOD-33", "name": "Soda 33cl",
                "base_unit": {"name": "canette", "price_retail": "450"}
            })),
        )
        .await?;
    let shop = Shop {
        depot,
        staff,
        admin: admin.clone(),
        biere_id: id_of(&b)?,
        biere: b["packagings"][0]["id"].as_str().unwrap_or_default().into(),
        biere_casier: b["packagings"][1]["id"].as_str().unwrap_or_default().into(),
        soda: s["packagings"][0]["id"].as_str().unwrap_or_default().into(),
    };
    stock_in(
        c,
        &admin,
        depot,
        "stock-biere-01",
        &shop.biere_casier,
        2,
        "12000",
    )
    .await?;
    stock_in(c, &admin, depot, "stock-soda-01", &shop.soda, 1, "500").await?;
    Ok(shop)
}

async fn stock_in(
    c: &Ctx,
    admin: &str,
    depot: Uuid,
    key: &str,
    pk: &str,
    qty: i64,
    cost: &str,
) -> R {
    let (s, v) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/stock/adjustments"),
            admin,
            Some(json!({
                "idempotency_key": key, "reason": "init",
                "lines": [{"packaging_id": pk, "quantity": qty, "unit_cost": cost}]
            })),
        )
        .await?;
    assert_eq!(s, StatusCode::OK, "{v}");
    Ok(())
}

/// Vente d'une unité au montant `amount` (paiement hors caisse), avec motif de dérogation optionnel.
async fn sell(
    c: &Ctx,
    token: &str,
    depot: Uuid,
    key: &str,
    pk: &str,
    amount: &str,
    reason: Option<&str>,
) -> R<(StatusCode, Value)> {
    c.call(
        Method::POST,
        &format!("/depots/{depot}/sales"),
        token,
        Some(json!({"customer_id": common::WALK_IN,
            "idempotency_key": key,
            "lines": [{"packaging_id": pk, "quantity": 1}],
            "payments": [{"method": "bank_transfer", "amount": amount}],
            "loss_override_reason": reason,
        })),
    )
    .await
}

#[sqlx::test]
async fn sale_below_threshold_warns_without_blocking(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let s = shop(&c).await?;
    c.call(
        Method::PUT,
        "/settings/margin",
        &s.admin,
        Some(json!({"min_margin_percent": "30"})),
    )
    .await?;
    // Coût 500, prix 650 : marge 23,08 % < 30 % : vendu, avec avertissement.
    let (st, v) = sell(
        &c,
        &s.staff,
        s.depot,
        "vente-marge-01",
        &s.biere,
        "650",
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    assert_eq!(
        v["margin_warnings"].as_array().map(Vec::len),
        Some(1),
        "{v}"
    );
    assert_eq!(v["loss_overrides"].as_array().map(Vec::len), Some(0), "{v}");
    Ok(())
}

#[sqlx::test]
async fn product_threshold_replaces_global_for_warnings(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let s = shop(&c).await?;
    c.call(
        Method::PUT,
        "/settings/margin",
        &s.admin,
        Some(json!({"min_margin_percent": "30"})),
    )
    .await?;
    // Surcharge produit 10 % : la marge 23,08 % est alors au-dessus du seuil, sans avertissement.
    let (st, _) = c
        .call(
            Method::PATCH,
            &format!("/products/{}", s.biere_id),
            &s.admin,
            Some(json!({"margin_threshold": "10"})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK);
    let (st, v) = sell(
        &c,
        &s.staff,
        s.depot,
        "vente-seuil-01",
        &s.biere,
        "650",
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    assert_eq!(
        v["margin_warnings"].as_array().map(Vec::len),
        Some(0),
        "{v}"
    );
    Ok(())
}

#[sqlx::test]
async fn sale_at_loss_needs_admin_and_reason_then_is_audited(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let s = shop(&c).await?;
    // Soda : coût 500, prix 450 → vente à perte.
    let (st, v) = sell(
        &c,
        &s.staff,
        s.depot,
        "perte-staff-01",
        &s.soda,
        "450",
        Some("fin de stock"),
    )
    .await?;
    assert_eq!(st, StatusCode::FORBIDDEN, "Staff sans dérogation : {v}");

    let (st, v) = sell(
        &c,
        &s.admin,
        s.depot,
        "perte-sans-motif",
        &s.soda,
        "450",
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "{v}");
    assert_eq!(v["error"]["code"], "SALE_AT_LOSS", "{v}");
    let (st, v) = sell(
        &c,
        &s.admin,
        s.depot,
        "perte-sans-motif",
        &s.soda,
        "450",
        Some("   "),
    )
    .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "motif blanc refusé : {v}");

    // Refus précédents : rien n'est sorti du stock (transaction annulée).
    let (st, v) = sell(
        &c,
        &s.admin,
        s.depot,
        "perte-admin-01",
        &s.soda,
        "450",
        Some("fin de stock"),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    assert_eq!(v["loss_overrides"].as_array().map(Vec::len), Some(1), "{v}");
    assert!(
        c.audit_actions()
            .await?
            .iter()
            .any(|a| a == "sale.loss_override"),
        "dérogation auditée"
    );
    Ok(())
}

#[sqlx::test]
async fn purchase_warns_when_cump_falls_below_threshold(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let s = shop(&c).await?;
    c.call(
        Method::PUT,
        "/settings/margin",
        &s.admin,
        Some(json!({"min_margin_percent": "20"})),
    )
    .await?;
    let (_, f) = c
        .call(
            Method::POST,
            "/suppliers",
            &s.admin,
            Some(json!({"code": "F1", "name": "Brasserie"})),
        )
        .await?;
    let url = format!("/depots/{}/purchases", s.depot);
    let buy = |key: &str, cost: &str| {
        json!({
            "idempotency_key": key, "supplier_id": id_of(&f).unwrap_or_default(),
            "supplier_reference": "FAC-1",
            "lines": [{"packaging_id": s.biere_casier, "quantity": 1, "unit_cost": cost}],
            "payments": []
        })
    };
    // CUMP reste à 500 (marge 23,08 %) : pas d'avertissement.
    let (st, v) = c
        .call(
            Method::POST,
            &url,
            &s.admin,
            Some(buy("achat-cump-01", "12000")),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    assert_eq!(
        v["margin_warnings"].as_array().map(Vec::len),
        Some(0),
        "{v}"
    );
    // Casier à 24 000 : CUMP ≈ 666,67, marge négative : achat enregistré, avertissement renvoyé.
    let (st, v) = c
        .call(
            Method::POST,
            &url,
            &s.admin,
            Some(buy("achat-cump-02", "24000")),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    assert_eq!(
        v["margin_warnings"].as_array().map(Vec::len),
        Some(1),
        "{v}"
    );
    Ok(())
}

#[sqlx::test]
async fn packaging_price_below_threshold_needs_admin_and_reason(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let s = shop(&c).await?;
    c.call(
        Method::PUT,
        "/settings/margin",
        &s.admin,
        Some(json!({"min_margin_percent": "30"})),
    )
    .await?;
    let (_, sup) = c.user("chef", Role::Superuser).await?;
    let url = format!("/products/{}/packagings/{}", s.biere_id, s.biere_casier);

    // Casier à 500 : coût de revient 12 000 : sous le seuil.
    let (st, v) = c
        .call(
            Method::PATCH,
            &url,
            &s.admin,
            Some(json!({"price_wholesale": "500"})),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "motif manquant : {v}");
    assert_eq!(v["error"]["code"], "MARGIN_BELOW_THRESHOLD", "{v}");

    let (st, v) = c
        .call(
            Method::PATCH,
            &url,
            &sup,
            Some(json!({"price_wholesale": "500", "margin_reason": "promo"})),
        )
        .await?;
    assert_eq!(
        st,
        StatusCode::FORBIDDEN,
        "Superuser ne peut pas descendre sous le seuil : {v}"
    );

    let (st, v) = c
        .call(
            Method::PATCH,
            &url,
            &s.admin,
            Some(json!({"price_wholesale": "500", "margin_reason": "déstockage"})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert!(
        c.audit_actions()
            .await?
            .iter()
            .any(|a| a == "packaging.price_change")
    );

    // Prix au-dessus du seuil : pas de motif exigé (marge 40 %).
    let (st, v) = c
        .call(
            Method::PATCH,
            &url,
            &s.admin,
            Some(json!({"price_wholesale": "20000"})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    Ok(())
}

#[sqlx::test]
async fn offline_sale_at_loss_is_applied_and_traced_in_audit(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let s = shop(&c).await?;
    // Soda : coût 500, vendu hors ligne à 450. La vente est conclue : elle est appliquée, la
    // perte est tracée dans l'audit `sale.offline_sync` (pas de refus hors ligne).
    let body = json!({"operations": [{
        "operation_id": Uuid::new_v4(),
        "kind": "sale",
        "client_created_at": "2026-12-16T10:00:00Z",
        "offline_ref": "HL-CAISSE1-0042",
        "sale": {
            "price_type": "retail",
            "walk_in": {"phone": "0612345678"},
            "lines": [{"packaging_id": s.soda, "quantity": 1, "unit_price": "450"}],
            "payments": [{"method": "bank_transfer", "amount": "450"}]
        }
    }]});
    let (st, v) = c
        .call(
            Method::POST,
            &format!("/depots/{}/sync/push", s.depot),
            &s.admin,
            Some(body),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_eq!(v["results"][0]["status"], "applied", "{v}");
    let losses: Value =
        sqlx::query_scalar("SELECT new_values FROM audit_logs WHERE action = 'sale.offline_sync'")
            .fetch_one(&c.db)
            .await?;
    assert_eq!(
        losses["losses"].as_array().map(Vec::len),
        Some(1),
        "{losses}"
    );
    Ok(())
}

#[sqlx::test]
async fn quote_conversion_at_loss_needs_admin_and_reason(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let s = shop(&c).await?;
    let (st, q) = c
        .call(
            Method::POST,
            &format!("/depots/{}/quotes", s.depot),
            &s.admin,
            Some(json!({
                "idempotency_key": "devis-perte-01",
                "lines": [{"packaging_id": s.soda, "quantity": 1}],
                "valid_until": (Utc::now() + Duration::days(7)).date_naive(),
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{q}");
    let convert = format!("/quotes/{}/convert", id_of(&q)?);
    let pay = |key: &str, reason: Option<&str>| {
        json!({"customer_id": common::WALK_IN,
            "idempotency_key": key,
            "payments": [{"method": "bank_transfer", "amount": "450"}],
            "loss_override_reason": reason,
        })
    };
    let (st, v) = c
        .call(
            Method::POST,
            &convert,
            &s.staff,
            Some(pay("conv-staff-01", Some("fin"))),
        )
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN, "Staff refusé : {v}");
    let (st, v) = c
        .call(
            Method::POST,
            &convert,
            &s.admin,
            Some(pay("conv-sans-motif", None)),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "{v}");
    assert_eq!(v["error"]["code"], "SALE_AT_LOSS", "{v}");
    let (st, v) = c
        .call(
            Method::POST,
            &convert,
            &s.admin,
            Some(pay("conv-admin-01", Some("fin de stock"))),
        )
        .await?;
    assert!(st.is_success(), "{v}");
    assert_eq!(v["loss_overrides"].as_array().map(Vec::len), Some(1), "{v}");
    Ok(())
}

#[sqlx::test]
async fn purchase_checks_priced_packaging_when_base_unit_has_no_price(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let s = shop(&c).await?;
    c.call(
        Method::PUT,
        "/settings/margin",
        &s.admin,
        Some(json!({"min_margin_percent": "20"})),
    )
    .await?;
    // Eau : pas de prix sur l'unité de base, seulement sur le casier (24 bouteilles, 20 000).
    let (_, e) = c
        .call(
            Method::POST,
            "/products",
            &s.admin,
            Some(json!({
                "sku": "EAU-1", "name": "Eau 1,5l",
                "base_unit": {"name": "bouteille"},
                "packagings": [{"name": "casier", "units_per_package": 24, "price_wholesale": "20000"}]
            })),
        )
        .await?;
    let casier = e["packagings"][1]["id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    stock_in(&c, &s.admin, s.depot, "stock-eau-01", &casier, 1, "12000").await?;
    let (_, f) = c
        .call(
            Method::POST,
            "/suppliers",
            &s.admin,
            Some(json!({"code": "F2", "name": "Source"})),
        )
        .await?;
    let url = format!("/depots/{}/purchases", s.depot);
    let buy = |key: &str, cost: &str| {
        json!({
            "idempotency_key": key, "supplier_id": id_of(&f).unwrap_or_default(),
            "supplier_reference": "FAC-2",
            "lines": [{"packaging_id": casier, "quantity": 1, "unit_cost": cost}],
            "payments": []
        })
    };
    // Coût moyen après achat 18 000 le casier pour un prix de 20 000 : marge 40 %, pas d'alerte.
    let (st, v) = c
        .call(
            Method::POST,
            &url,
            &s.admin,
            Some(buy("achat-eau-01", "12000")),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    assert_eq!(
        v["margin_warnings"].as_array().map(Vec::len),
        Some(0),
        "{v}"
    );
    // Casier à 26 000 : CUMP ≈ 16,7 % de marge, sous le seuil 20 % : avertissement.
    let (st, v) = c
        .call(
            Method::POST,
            &url,
            &s.admin,
            Some(buy("achat-eau-02", "26000")),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    assert_eq!(
        v["margin_warnings"].as_array().map(Vec::len),
        Some(1),
        "{v}"
    );
    Ok(())
}

#[sqlx::test]
async fn discount_that_brings_line_below_cost_is_a_loss(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let s = shop(&c).await?;
    // Bouteille : coût 500 (casier 12 000 / 24), prix 650 sans remise → pas de perte.
    let sale = |key: &str, discount: &str, reason: Option<&str>, amount: &str| {
        let mut body = json!({
            "customer_id": common::WALK_IN,
            "idempotency_key": key,
            "lines": [{"packaging_id": s.biere, "quantity": 1, "discount": discount}],
            "payments": [{"method": "bank_transfer", "amount": amount}],
        });
        if let Some(r) = reason {
            body["loss_override_reason"] = json!(r);
        }
        body
    };
    let (st, v) = c
        .call(
            Method::POST,
            &format!("/depots/{}/sales", s.depot),
            &s.admin,
            Some(sale("remise-sans-perte", "0", None, "650")),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{v}");

    // Remise de 200 : 650 − 200 = 450 < 500 → perte, même si le prix catalogue est au-dessus du coût.
    let (st, v) = c
        .call(
            Method::POST,
            &format!("/depots/{}/sales", s.depot),
            &s.admin,
            Some(sale("remise-perte-01", "200", None, "450")),
        )
        .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST, "{v}");
    assert_eq!(v["error"]["code"], "SALE_AT_LOSS", "{v}");
    let message = v["error"]["message"].as_str().unwrap_or_default();
    assert!(
        message.contains("Bière Brasserie 65cl (bouteille)"),
        "produit nommé : {v}"
    );

    let (st, v) = c
        .call(
            Method::POST,
            &format!("/depots/{}/sales", s.depot),
            &s.admin,
            Some(sale(
                "remise-perte-02",
                "200",
                Some("geste commercial"),
                "450",
            )),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    assert_eq!(v["loss_overrides"][0]["name"], "bouteille", "{v}");
    Ok(())
}
