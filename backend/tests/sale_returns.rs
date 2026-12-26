//! Retours partiels : remise en stock au coût d'origine, remboursement espèces / avoir / hors
//! caisse, reliquats exacts, idempotence, droits, blocage de l'annulation.
mod common;

use axum::http::{Method, StatusCode};
use common::{Ctx, R, id_of};
use gstock27_backend::models::user::Role;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

/// D1, bière (bouteille 650), 2 casiers de 24 à 12 000 (CUMP 500), caisse ouverte à 0.
async fn shop(c: &Ctx, admin: &str) -> R<(Uuid, String)> {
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
        .call(
            Method::POST,
            "/products",
            admin,
            Some(json!({
                "sku": "BRA", "name": "Bière",
                "base_unit": {"name": "bouteille", "price_retail": "650"},
                "packagings": [{"name": "casier", "units_per_package": 24}]
            })),
        )
        .await?;
    let pk = |i: usize| {
        p["packagings"][i]["id"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    };
    let (st, r) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/stock/adjustments"),
            admin,
            Some(json!({
                "idempotency_key": "stock-init-01", "reason": "stock initial",
                "lines": [{"packaging_id": pk(1), "quantity": 2, "unit_cost": "12000"}]
            })),
        )
        .await?;
    assert_eq!(st, StatusCode::OK, "{r}");
    let (st, s) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/cash-sessions"),
            admin,
            Some(json!({"opening_float": "0"})),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{s}");
    Ok((depot, pk(0)))
}

async fn stock(c: &Ctx, admin: &str, depot: Uuid) -> R<(i64, String)> {
    let (_, l) = c
        .call(Method::GET, &format!("/depots/{depot}/stock"), admin, None)
        .await?;
    Ok((
        l["items"][0]["quantity_base"].as_i64().unwrap_or(-1),
        l["items"][0]["stock_value"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
    ))
}

async fn cash(c: &Ctx, token: &str) -> R<String> {
    let (_, s) = c
        .call(Method::GET, "/cash-sessions/current", token, None)
        .await?;
    Ok(s["current_cash"].as_str().unwrap_or_default().to_string())
}

fn ret(key: &str, method: &str, lines: Value) -> Value {
    json!({"idempotency_key": key, "reason": "client mécontent", "refund_method": method, "lines": lines})
}

#[sqlx::test]
async fn partial_returns_restock_refund_and_block_cancel(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (staff_id, staff) = c.user("vendeur", Role::Staff).await?;
    let (depot, bottle) = shop(&c, &admin).await?;
    let (st, _) = c
        .call(
            Method::PATCH,
            &format!("/users/{staff_id}"),
            &admin,
            Some(json!({"depot_ids": [depot]})),
        )
        .await?;
    assert_eq!(st, StatusCode::OK);

    // 3 bouteilles en espèces (1 casier ouvert) : stock 45 / 22 500, caisse 1 950.
    let (st, s) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/sales"),
            &admin,
            Some(json!({"walk_in": {"phone": "0600000000"}, "idempotency_key": "vente-0001", "lines": [{"packaging_id": bottle, "quantity": 3}],
                        "payments": [{"method": "cash", "amount": "1950"}]})),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{s}");
    let sale = id_of(&s)?;
    let line = s["lines"][0]["id"].as_str().unwrap_or_default().to_string();
    let url = format!("/sales/{sale}/returns");

    // Staff refusé.
    let (st, _) = c
        .call(
            Method::POST,
            &url,
            &staff,
            Some(ret(
                "retour-0001",
                "cash",
                json!([{"sale_line_id": line, "quantity": 1}]),
            )),
        )
        .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);

    // Retour 1 bouteille remise en stock au coût d'origine (500), 650 rendus en espèces.
    let body = ret(
        "retour-0001",
        "cash",
        json!([{"sale_line_id": line, "quantity": 1}]),
    );
    let (st, r1) = c.call(Method::POST, &url, &admin, Some(body)).await?;
    assert_eq!(st, StatusCode::CREATED, "{r1}");
    assert_eq!(
        r1["number"].as_str(),
        Some(
            format!(
                "D1-R{}-000001",
                r1["created_at"]
                    .as_str()
                    .unwrap_or_default()
                    .get(..4)
                    .unwrap_or_default()
            )
            .as_str()
        )
    );
    assert_eq!(
        (r1["refund_total"].as_str(), r1["cost_total"].as_str()),
        (Some("650"), Some("500"))
    );
    assert_eq!(
        (
            r1["user_name"].as_str(),
            r1["lines"][0]["product_name"].as_str()
        ),
        (Some("admin"), Some("Bière"))
    );
    assert_eq!(stock(&c, &admin, depot).await?, (46, "23000".into()));
    assert_eq!(cash(&c, &admin).await?, "1300");

    // Rejeu : même réponse, aucun effet ; clé réutilisée pour autre chose : 409.
    let body = ret(
        "retour-0001",
        "cash",
        json!([{"sale_line_id": line, "quantity": 1}]),
    );
    let (st, again) = c.call(Method::POST, &url, &admin, Some(body)).await?;
    assert_eq!((st, &again["id"]), (StatusCode::OK, &r1["id"]));
    let body = ret(
        "retour-0001",
        "other",
        json!([{"sale_line_id": line, "quantity": 1}]),
    );
    assert_eq!(
        c.call(Method::POST, &url, &admin, Some(body)).await?.0,
        StatusCode::CONFLICT
    );
    assert_eq!(cash(&c, &admin).await?, "1300");

    // Trop retourné, remboursement à crédit d'un passage (sans compte) : refusés sans effet.
    for (key, method, q) in [("retour-0002", "other", 3), ("retour-0003", "credit", 1)] {
        let body = ret(key, method, json!([{"sale_line_id": line, "quantity": q}]));
        assert_eq!(
            c.call(Method::POST, &url, &admin, Some(body)).await?.0,
            StatusCode::BAD_REQUEST,
            "{key}"
        );
    }

    // Solde de la ligne : 2 bouteilles défectueuses (pas de remise en stock), remboursées hors
    // caisse ; reliquats exacts 1 300 / 1 000.
    let body = ret(
        "retour-0004",
        "other",
        json!([{"sale_line_id": line, "quantity": 2, "restock": false}]),
    );
    let (st, r2) = c.call(Method::POST, &url, &admin, Some(body)).await?;
    assert_eq!(st, StatusCode::CREATED, "{r2}");
    assert_eq!(
        (r2["refund_total"].as_str(), r2["cost_total"].as_str()),
        (Some("1300"), Some("1000"))
    );
    assert_eq!(r2["lines"][0]["restocked"], false);
    assert_eq!(stock(&c, &admin, depot).await?, (46, "23000".into()));
    assert_eq!(cash(&c, &admin).await?, "1300");
    let body = ret(
        "retour-0005",
        "other",
        json!([{"sale_line_id": line, "quantity": 1}]),
    );
    assert_eq!(
        c.call(Method::POST, &url, &admin, Some(body)).await?.0,
        StatusCode::BAD_REQUEST
    );

    // Détail de vente : quantité retournée ; annulation bloquée ; liste des retours.
    let (_, detail) = c
        .call(Method::GET, &format!("/sales/{sale}"), &admin, None)
        .await?;
    assert_eq!(detail["lines"][0]["returned_quantity"], 3);
    let (st, _) = c
        .call(
            Method::POST,
            &format!("/sales/{sale}/cancel"),
            &admin,
            Some(json!({"reason": "x"})),
        )
        .await?;
    assert_eq!(st, StatusCode::CONFLICT);
    let (st, list) = c.call(Method::GET, &url, &staff, None).await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(list.as_array().map(Vec::len), Some(2));
    assert!(
        c.audit_actions()
            .await?
            .iter()
            .filter(|a| *a == "sale.return")
            .count()
            == 2
    );
    Ok(())
}

#[sqlx::test]
async fn credit_refund_with_exact_remainders(db: PgPool) -> R {
    let c = Ctx::new(db)?;
    common::walk_in(&c.db).await?;
    let (_, admin) = c.user("admin", Role::Admin).await?;
    let (depot, bottle) = shop(&c, &admin).await?;
    let (_, cu) = c
        .call(
            Method::POST,
            "/customers",
            &admin,
            Some(json!({"phone": "0600000000", "code": "C1", "name": "Bar X", "credit_limit": "5000"})),
        )
        .await?;
    let customer = id_of(&cu)?;
    // 3 bouteilles − remise 950 = 1 000 à crédit : 1 000 / 3 ne tombe pas juste.
    let (st, s) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/sales"),
            &admin,
            Some(
                // Remise de 950 : 1 950 − 950 = 1 000 < coût 1 500 → vente à perte, dérogation Admin.
                json!({"idempotency_key": "vente-cred-01", "customer_id": customer,
                        "lines": [{"packaging_id": bottle, "quantity": 3, "discount": "950"}],
                        "payments": [{"method": "credit", "amount": "1000"}],
                        "loss_override_reason": "remise commerciale"}),
            ),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED, "{s}");
    let sale = id_of(&s)?;
    let line = s["lines"][0]["id"].as_str().unwrap_or_default().to_string();
    let url = format!("/sales/{sale}/returns");
    let mut refunds = Vec::new();
    for (i, q) in [1, 1, 1].into_iter().enumerate() {
        let body = ret(
            &format!("retour-cred-{i:02}"),
            "credit",
            json!([{"sale_line_id": line, "quantity": q}]),
        );
        let (st, r) = c.call(Method::POST, &url, &admin, Some(body)).await?;
        assert_eq!(st, StatusCode::CREATED, "{r}");
        refunds.push(r["refund_total"].as_str().unwrap_or_default().to_string());
    }
    assert_eq!(refunds, ["333.3333", "333.3333", "333.3334"]);
    // Dette soldée exactement ; stock revenu au coût d'origine (3 × 500).
    let (_, cu) = c
        .call(Method::GET, &format!("/customers/{customer}"), &admin, None)
        .await?;
    assert_eq!(cu["balance"].as_str(), Some("0"));
    assert_eq!(stock(&c, &admin, depot).await?, (48, "24000".into()));
    let (_, ledger) = c
        .call(
            Method::GET,
            &format!("/customers/{customer}/ledger"),
            &admin,
            None,
        )
        .await?;
    let items = ledger["items"].as_array().cloned().unwrap_or_default();
    assert_eq!(
        items
            .iter()
            .filter(|e| e["entry_type"] == "sale_return")
            .count(),
        3
    );
    assert!(items.iter().all(|e| e["sale_number"].is_string()));
    Ok(())
}
