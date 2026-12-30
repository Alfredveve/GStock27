//! Aides partagées des tests comptables (à déclarer avec `mod common; mod accounting_common;`).
#![allow(dead_code)]
use axum::http::{Method, StatusCode};
use rust_decimal::Decimal;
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
    let sh = depot_setup(c, admin, 100, "100000").await?;
    open_session(c, admin, sh.depot, "0").await?;
    Ok(sh)
}

/// Dépôt D1, `stock` sodas à 400 (aucun si 0), coffre alimenté de `fund`, sans session de caisse ;
/// soda, lavage, client C1.
pub async fn depot_setup(c: &Ctx, admin: &str, stock: i64, fund: &str) -> R<Shop> {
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
    if stock > 0 {
        let (s, r) = c
            .call(
                Method::POST,
                &format!("/depots/{depot}/stock/adjustments"),
                admin,
                Some(json!({"idempotency_key": "stock-init-01", "reason": "init",
                            "lines": [{"packaging_id": soda_pk, "quantity": stock, "unit_cost": "400"}]})),
            )
            .await?;
        assert_eq!(s, StatusCode::OK, "{r}");
    }
    c.fund_safe(depot, fund).await?;
    let (_, cu) = c
        .call(
            Method::POST,
            "/customers",
            admin,
            Some(json!({"phone": "0600000000", "code": "C1", "name": "Bar", "credit_limit": "100000"})),
        )
        .await?;
    Ok(Shop {
        depot,
        soda_pk,
        wash_pk,
        customer: id_of(&cu)?,
    })
}

/// Ouvre une session de caisse (201 exigé) ; renvoie son id.
pub async fn open_session(c: &Ctx, token: &str, depot: Uuid, float: &str) -> R<Uuid> {
    let (s, r) = c
        .call(
            Method::POST,
            &format!("/depots/{depot}/cash-sessions"),
            token,
            Some(json!({"opening_float": float})),
        )
        .await?;
    assert_eq!(s, StatusCode::CREATED, "{r}");
    id_of(&r)
}

/// Solde (Σ débits − Σ crédits) d'un compte, éventuellement d'un auxiliaire, sur tout le journal.
pub fn balance(journal: &Value, account: &str, aux: Option<&str>) -> Decimal {
    let dec = |v: &Value| {
        v.as_str()
            .and_then(|s| s.parse::<Decimal>().ok())
            .unwrap_or_default()
    };
    journal["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|e| e["lines"].as_array().into_iter().flatten())
        .filter(|l| l["account"] == account && aux.is_none_or(|a| l["auxiliary"] == a))
        .map(|l| dec(&l["debit"]) - dec(&l["credit"]))
        .sum()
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
    // Client passager de test (idempotent) : toute vente exige un client.
    sqlx::query(
        "INSERT INTO customers (id, code, name, phone) \
         VALUES ('00000000-0000-4000-8000-00000000c0de', 'PASSAGER', 'Passager', '0600000000') \
         ON CONFLICT (id) DO NOTHING",
    )
    .execute(&c.db)
    .await?;
    let lines: Vec<Value> = lines
        .iter()
        .map(|(pk, q)| json!({"packaging_id": pk, "quantity": q}))
        .collect();
    let payments: Vec<Value> = payments
        .iter()
        .map(|(m, a)| json!({"method": m, "amount": a}))
        .collect();
    let mut body = json!({"idempotency_key": key, "lines": lines, "payments": payments});
    // Sans client explicite, la vente part sur le passager de test.
    let cu = customer.unwrap_or_else(|| Uuid::from_u128(0x0000000000004000_800000000000c0de));
    body["customer_id"] = json!(cu);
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

/// Décale d'un mois en arrière toute l'activité enregistrée (horodatages des tables sources).
/// Les journaux en ajout seul ont leurs déclencheurs suspendus le temps de la mise à jour ;
/// `invoices` / `credit_notes` (immuables) ne sont pas touchées.
pub async fn shift_to_previous_month(db: &sqlx::PgPool) -> R {
    const SHIFTS: [(&str, &[&str]); 14] = [
        ("sales", &["created_at", "cancelled_at"]),
        ("sale_payments", &["created_at"]),
        ("sale_returns", &["created_at"]),
        ("purchases", &["created_at"]),
        ("supplier_ledger", &["created_at"]),
        ("customer_ledger", &["created_at"]),
        ("cash_sessions", &["opened_at", "closed_at"]),
        ("cash_movements", &["created_at"]),
        ("treasury_movements", &["created_at"]),
        ("stock_movements", &["created_at"]),
        ("expenses", &["created_at", "cancelled_at"]),
        ("commission_payouts", &["created_at"]),
        ("container_movements", &["created_at"]),
        ("data_imports", &["created_at"]),
    ];
    let mut tx = db.begin().await?;
    for (table, cols) in SHIFTS {
        let sets: Vec<String> = cols
            .iter()
            .map(|c| format!("{c} = {c} - interval '1 month'"))
            .collect();
        for sql in [
            format!("ALTER TABLE {table} DISABLE TRIGGER USER"),
            format!("UPDATE {table} SET {}", sets.join(", ")),
            format!("ALTER TABLE {table} ENABLE TRIGGER USER"),
        ] {
            sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
                .execute(&mut *tx)
                .await?;
        }
    }
    tx.commit().await?;
    Ok(())
}

/// Mois `offset` (0 = courant) au format AAAA-MM, en UTC.
pub async fn month(db: &sqlx::PgPool, offset: i32) -> R<String> {
    Ok(sqlx::query_scalar(
        "SELECT to_char(date_trunc('month', now() AT TIME ZONE 'UTC') + make_interval(months => $1), 'YYYY-MM')",
    )
    .bind(offset)
    .fetch_one(db)
    .await?)
}
