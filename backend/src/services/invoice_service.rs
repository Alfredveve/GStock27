//! Factures émises depuis une vente validée : une par vente, numéro continu par dépôt et par
//! année (compteur verrouillé dans la transaction), contenu figé (instantané émetteur / client,
//! lignes, montants, paiements), PDF A4. Sans TVA.
use chrono::{Datelike, Utc};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    dto::{
        common::{DEFAULT_LIMIT, MAX_LIMIT, Page},
        invoice::{InvoiceListParams, InvoiceResponse, IssueInvoice},
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{
        invoice::{Invoice, InvoiceLine},
        sale::PaymentMethod,
    },
    repositories::{
        audit_repo::{self, AuditEntry},
        credit_note_repo, customer_repo, depot_repo,
        invoice_repo::{self as repo, InvoiceFilter, NewInvoice},
        sale_repo, sale_return_repo, settings_repo,
    },
    services::{
        export_service::{self, Cell, Column, DocHeader, ExportFormat, Party, Table},
        report_export_service::{ExportFile, safe},
    },
    state::AppState,
};

fn not_found() -> AppError {
    AppError::NotFound("facture introuvable".into())
}

fn party(code: &str, name: &str, address: Option<&str>, phone: Option<&str>) -> Value {
    json!({ "code": code, "name": name, "address": address, "phone": phone })
}

async fn load(conn: &mut sqlx::PgConnection, id: Uuid) -> AppResult<InvoiceResponse> {
    let invoice = repo::find(conn, id).await?.ok_or_else(not_found)?;
    Ok(InvoiceResponse {
        lines: repo::lines(conn, id).await?,
        credit_notes: credit_note_repo::refs_for_invoice(conn, id).await?,
        invoice,
    })
}

/// Émet la facture d'une vente (tout utilisateur du dépôt). Déjà émise : renvoyée telle quelle
/// (`false`). Vente annulée ou avec retours : 409. Client requis (celui de la vente, ou
/// `customer_id` pour une vente anonyme). Auditée `invoice.issue`.
pub async fn issue(
    state: &AppState,
    auth: &AuthUser,
    sale_id: Uuid,
    req: IssueInvoice,
) -> AppResult<(bool, InvoiceResponse)> {
    let sale_not_found = || AppError::NotFound("vente introuvable".into());
    let mut tx = state.db.begin().await?;
    let (depot_id, status) = sale_repo::lock(&mut tx, sale_id)
        .await?
        .ok_or_else(sale_not_found)?;
    auth.ensure_depot_access(state, depot_id)
        .await
        .map_err(|_| sale_not_found())?;
    if let Some(id) = repo::id_for_sale(&mut tx, sale_id).await? {
        let existing = load(&mut tx, id).await?;
        tx.commit().await?;
        return Ok((false, existing));
    }
    if status != "completed" {
        return Err(AppError::Conflict(
            "vente annulée : facture impossible".into(),
        ));
    }
    if sale_return_repo::has_returns(&mut tx, sale_id).await? {
        return Err(AppError::Conflict(
            "vente avec retours : facture impossible".into(),
        ));
    }
    let sale = sale_repo::find(&mut tx, sale_id)
        .await?
        .ok_or_else(sale_not_found)?;
    let customer_id = match (sale.customer_id, req.customer_id) {
        (Some(a), Some(b)) if a != b => {
            return Err(AppError::BadRequest(
                "customer_id différent du client de la vente".into(),
            ));
        }
        (Some(a), _) | (None, Some(a)) => a,
        (None, None) => {
            return Err(AppError::BadRequest(
                "client requis pour facturer (customer_id)".into(),
            ));
        }
    };
    let customer = customer_repo::find(&mut tx, customer_id)
        .await?
        .ok_or_else(|| AppError::BadRequest(format!("client inconnu : {customer_id}")))?;
    let depot = depot_repo::find(&mut tx, depot_id)
        .await?
        .ok_or_else(|| AppError::NotFound("dépôt introuvable".into()))?;
    let lines = sale_repo::lines(&mut tx, sale_id).await?;
    let payments = sale_repo::payments(&mut tx, sale_id).await?;
    let credit_total: Decimal = payments
        .iter()
        .filter(|p| p.method == PaymentMethod::Credit.as_str())
        .map(|p| p.amount)
        .sum();

    let currency = settings_repo::currency(&mut tx).await?;
    let period = Utc::now().year();
    let seq = sale_repo::next_number(&mut tx, depot_id, "invoice", period).await?;
    let number = format!("{}-F{period}-{seq:06}", depot.code);
    let id = repo::insert(
        &mut tx,
        NewInvoice {
            depot_id,
            number: &number,
            sale_id,
            customer_id,
            issued_by: auth.id(),
            seller: party(
                &depot.code,
                &depot.name,
                depot.address.as_deref(),
                depot.phone.as_deref(),
            ),
            buyer: party(
                &customer.code,
                &customer.name,
                customer.address.as_deref(),
                customer.phone.as_deref(),
            ),
            sale_number: &sale.number,
            sale_date: sale.created_at,
            price_type: &sale.price_type,
            subtotal: sale.subtotal,
            discount_total: sale.discount_total,
            total: sale.total,
            deposit_total: sale.deposit_total,
            paid_total: sale.paid_total,
            change_due: sale.change_due,
            credit_total,
            currency_code: &currency.code,
            currency_label: &currency.label,
            payments: Value::Array(
                payments
                    .iter()
                    .map(|p| json!({ "method": p.method, "amount": p.amount, "reference": p.reference }))
                    .collect(),
            ),
        },
    )
    .await?;
    for l in &lines {
        repo::insert_line(
            &mut tx,
            id,
            &InvoiceLine {
                line_no: l.line_no,
                product_name: l.product_name.clone(),
                packaging_name: l.packaging_name.clone(),
                quantity: l.quantity,
                unit_price: l.unit_price,
                discount: l.discount,
                line_total: l.line_total,
            },
        )
        .await?;
    }
    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: Some(depot_id),
            action: "invoice.issue",
            entity_type: "invoice",
            entity_id: Some(id.to_string()),
            old_values: None,
            new_values: Some(json!({ "number": number, "sale_number": sale.number,
                                     "customer": customer.name, "total": sale.total })),
            reason: None,
            ip_address: None,
        },
    )
    .await?;
    let resp = load(&mut tx, id).await?;
    tx.commit().await?;
    Ok((true, resp))
}

pub async fn get(state: &AppState, auth: &AuthUser, id: Uuid) -> AppResult<InvoiceResponse> {
    let mut conn = state.db.acquire().await?;
    let resp = load(&mut conn, id).await?;
    drop(conn);
    auth.ensure_depot_access(state, resp.invoice.depot_id)
        .await
        .map_err(|_| not_found())?;
    Ok(resp)
}

pub async fn list(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    p: InvoiceListParams,
) -> AppResult<Page<Invoice>> {
    auth.ensure_depot_access(state, depot_id).await?;
    let limit = p.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let offset = p.offset.unwrap_or(0).max(0);
    let q =
        p.q.as_deref()
            .map(str::trim)
            .filter(|q| !q.is_empty())
            .map(|q| q.chars().take(50).collect::<String>());
    let items = repo::list(
        &state.db,
        InvoiceFilter {
            depot_id,
            from: p.from,
            to: p.to,
            customer_id: p.customer_id,
            q,
            limit,
            offset,
        },
    )
    .await?;
    Ok(Page {
        items,
        limit,
        offset,
    })
}

fn payment_label(method: &str) -> &'static str {
    match method {
        "cash" => "Espèces",
        "mobile_money" => "Mobile money",
        "card" => "Carte",
        "bank_transfer" => "Virement",
        "credit" => "Crédit client",
        _ => "Autre",
    }
}

/// Partie figée (JSONB `seller`/`buyer`) → bloc d'en-tête du document.
pub fn doc_party(label: &'static str, v: &Value) -> Party {
    let s = |k: &str| {
        v.get(k)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim()
            .to_string()
    };
    let lines = [
        if s("code").is_empty() {
            String::new()
        } else {
            format!("Code {}", s("code"))
        },
        s("address"),
        if s("phone").is_empty() {
            String::new()
        } else {
            format!("Tél. {}", s("phone"))
        },
    ]
    .into_iter()
    .filter(|x| !x.is_empty())
    .collect();
    Party {
        label,
        name: s("name"),
        lines,
    }
}

fn money_row(label: String, amount: Decimal) -> Vec<Cell> {
    vec![
        Cell::Text(label),
        Cell::Empty,
        Cell::Empty,
        Cell::Empty,
        Cell::Money(amount),
    ]
}

/// Tableau du document (PDF A4 portrait), identique à l'instantané figé.
pub fn document(r: &InvoiceResponse) -> AppResult<Table> {
    let i = &r.invoice;
    let header = DocHeader {
        kind: "Facture",
        number: i.number.clone(),
        meta: vec![
            ("Date", i.issued_at.format("%d/%m/%Y").to_string()),
            (
                "Vente",
                format!("{} du {}", i.sale_number, i.sale_date.format("%d/%m/%Y")),
            ),
            (
                "Tarif",
                match i.price_type.as_str() {
                    "wholesale" => "Gros",
                    "mixed" => "Mixte",
                    _ => "Détail",
                }
                .to_string(),
            ),
        ],
        seller: doc_party("Émetteur", &i.seller),
        buyer: doc_party("Facturé à", &i.buyer),
    };
    let rows = r
        .lines
        .iter()
        .map(|l| {
            vec![
                Cell::Text(format!("{} ({})", l.product_name, l.packaging_name)),
                Cell::Int(l.quantity),
                Cell::Money(l.unit_price),
                if l.discount.is_zero() {
                    Cell::Empty
                } else {
                    Cell::Money(l.discount)
                },
                Cell::Money(l.line_total),
            ]
        })
        .collect();
    let mut summary = Vec::new();
    if !i.deposit_total.is_zero() {
        summary.push(money_row("Consigne emballages".into(), i.deposit_total));
        let due = i
            .total
            .checked_add(i.deposit_total)
            .ok_or_else(|| AppError::Internal("montant hors limites".into()))?;
        summary.push(money_row("Total à payer".into(), due));
    }
    for p in i.payments.as_array().map(Vec::as_slice).unwrap_or_default() {
        let method = p.get("method").and_then(Value::as_str).unwrap_or_default();
        let amount = p
            .get("amount")
            .and_then(|a| match a {
                Value::String(s) => s.parse::<Decimal>().ok(),
                other => other.to_string().parse::<Decimal>().ok(),
            })
            .unwrap_or_default();
        let label = if method == PaymentMethod::Credit.as_str() {
            "Reste dû (compte client)".to_string()
        } else {
            format!("Payé ({})", payment_label(method).to_lowercase())
        };
        summary.push(money_row(label, amount));
    }
    if !i.change_due.is_zero() {
        summary.push(money_row("Monnaie rendue".into(), i.change_due));
    }
    Ok(Table {
        title: format!("Facture {}", i.number),
        subtitle: Vec::new(),
        columns: vec![
            Column {
                header: "Article",
                width_mm: 62.0,
            },
            Column {
                header: "Qté",
                width_mm: 14.0,
            },
            Column {
                header: "Prix unitaire",
                width_mm: 40.0,
            },
            Column {
                header: "Remise",
                width_mm: 32.0,
            },
            Column {
                header: "Montant",
                width_mm: 38.0,
            },
        ],
        rows,
        totals: Some(vec![
            Cell::Text("Total".into()),
            Cell::Empty,
            Cell::Empty,
            if i.discount_total.is_zero() {
                Cell::Empty
            } else {
                Cell::Money(i.discount_total)
            },
            Cell::Money(i.total),
        ]),
        summary,
        notes: vec![
            format!(
                "{} TVA non applicable.",
                export_service::amounts_note(&i.currency_label)
            ),
            format!(
                "Facture émise le {} par {}. Document figé : toute correction passe par un retour et son avoir.",
                i.issued_at.format("%d/%m/%Y %H:%M UTC"),
                i.issued_by_name
            ),
        ],
        currency: Some(i.currency_label.clone()),
        portrait: true,
        header: Some(header),
    })
}

pub async fn pdf(state: &AppState, auth: &AuthUser, id: Uuid) -> AppResult<ExportFile> {
    let r = get(state, auth, id).await?;
    let table = document(&r)?;
    Ok(ExportFile {
        bytes: export_service::render(&table, ExportFormat::Pdf)?,
        content_type: ExportFormat::Pdf.content_type(),
        filename: format!("facture-{}.pdf", safe(&r.invoice.number)),
    })
}
