//! Aides partagées des tests comptables (à déclarer avec `mod common; mod accounting_common;`).
#![allow(dead_code)]
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::common::{Ctx, R, id_of};

/// Ligne lue : (compte, auxiliaire, débit, crédit).
pub type Row = (String, Option<String>, String, String);

pub struct Shop {
    pub depot: Uuid,
    /// Conditionnement de base du soda (650, 100 en stock).
    pub soda_pk: String,
    /// Service « Lavage » (1000).
    pub wash_pk: String,
    /// Client C1 (plafond 100000).
    pub customer: Uuid,
}

/// Dépôt D1, coffre alimenté, session de caisse ouverte (fond 0) ; soda, lavage, client C1.
pub async fn shop(c: &Ctx, admin: &str) -> R<Shop> {
    let (s, d) = c
        .call(
            Method::POST,
            "/depots",
            admin,
            Some(json!({"code": "D1", "name": "Central"})),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{d}");
    let depot = id_of(&d)?;
    let (_, p) = c
        .call(
            Method::POST,
            "/products",
            admin,
            Some(json!({"sku": "SOD", "name": "Soda",
                        "base_unit": {"name": "bouteille", "price_retail": "650"}})),
        )
        .await?;
    let soda_pk = p["packagings"][0]["id"].as_str().ok_or("soda")?.to_string();
    let (_, w) = c
        .call(
            Method::POST,
            "/products",
            admin,
            Some(json!({"sku": "LAV", "name": "Lavage", "kind": "service",
                        "base_unit": {"name": "prestation", "price_retail": "1000"}})),
        )
        .await?;
    let wash_pk = w["packagings"][0]["id"]
        .as_str()
        .ok_or("lavage")?
        .to_string();
    let (s, r) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/stock/adjustments"),
            admin,
            Some(json!({"idempotency_key": "stock-init-01", "reason": "init",
                        "lines": [{"packaging_id": soda_pk, "quantity": 100, "unit_cost": "400"}]})),
        )
        .await?;
    assert_eq!(s, StatusCode::OK, "{r}");
    c.fund_safe(depot, "100000").await?;
    let (s, r) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/cash-sessions"),
            admin,
            Some(json!({"opening_float": "0"})),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{r}");
    let (_, cu) = c
        .call(
            Method::POST,
            "/customers",
            admin,
            Some(json!({"code": "C1", "name": "Bar", "credit_limit": "100000"})),
        )
        .await?;
    Ok(Shop {
        depot,
        soda_pk,
        wash_pk,
        customer: id_of(&cu)?,
    })
}

/// Journal du mois courant (ou `period` AAAA-MM) ; 200 exigé.
pub async fn journal(c: &Ctx, admin: &str, period: Option<&str>) -> R<Value> {
    let uri = match period {
        Some(p) => format!("/accounting/journal?period={p}"),
        None => "/accounting/journal".to_string(),
    };
    let (s, v) = c.call(Method::GET, &uri, admin, None).await?;
    assert_eq!(s, StatusCode::OK, "{v}");
    Ok(v)
}

pub fn find_entry<'a>(journal: &'a Value, source_type: &str, source_id: &str) -> Option<&'a Value> {
    journal["entries"]
        .as_array()?
        .iter()
        .find(|e| e["source_type"] == source_type && e["source_id"] == source_id)
}

/// Lignes d'une écriture, triées (vide si l'écriture n'existe pas).
pub fn entry_lines(journal: &Value, source_type: &str, source_id: &str) -> Vec<Row> {
    let mut rows: Vec<Row> = find_entry(journal, source_type, source_id)
        .and_then(|e| e["lines"].as_array())
        .map(|ls| {
            ls.iter()
                .map(|l| {
                    (
                        l["account"].as_str().unwrap_or_default().to_string(),
                        l["auxiliary"].as_str().map(str::to_string),
                        l["debit"].as_str().unwrap_or_default().to_string(),
                        l["credit"].as_str().unwrap_or_default().to_string(),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    rows.sort();
    rows
}

/// Raccourci d'attendu : `row("411", Some("C1"), "1650", "0")`.
pub fn row(account: &str, aux: Option<&str>, debit: &str, credit: &str) -> Row {
    (
        account.to_string(),
        aux.map(str::to_string),
        debit.to_string(),
        credit.to_string(),
    )
}

/// Vente (201 exigé) ; `lines` = [(conditionnement, quantité)], `payments` = [(mode, montant)].
pub async fn sell(
    c: &Ctx,
    token: &str,
    depot: Uuid,
    key: &str,
    customer: Option<Uuid>,
    lines: &[(&str, i64)],
    payments: &[(&str, &str)],
) -> R<Uuid> {
    let lines: Vec<Value> = lines
        .iter()
        .map(|(pk, q)| json!({"packaging_id": pk, "quantity": q}))
        .collect();
    let payments: Vec<Value> = payments
        .iter()
        .map(|(m, a)| json!({"method": m, "amount": a}))
        .collect();
    let mut body = json!({"idempotency_key": key, "lines": lines, "payments": payments});
    if let Some(cu) = customer {
        body["customer_id"] = json!(cu);
    }
    let (s, v) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/sales"),
            token,
            Some(body),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    id_of(&v)
}

/// Écritures d'un type de source : (journal, pièce, lignes triées), dans l'ordre du journal.
pub fn entries_by_type(journal: &Value, source_type: &str) -> Vec<(String, String, Vec<Row>)> {
    journal["entries"]
        .as_array()
        .map(|es| {
            es.iter()
                .filter(|e| e["source_type"] == source_type)
                .map(|e| {
                    let id = e["source_id"].as_str().unwrap_or_default();
                    (
                        e["journal"].as_str().unwrap_or_default().to_string(),
                        e["piece"].as_str().unwrap_or_default().to_string(),
                        entry_lines(journal, source_type, id),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}
