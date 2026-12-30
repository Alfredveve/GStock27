//! Avoirs : émis automatiquement, dans la transaction du retour, pour tout retour sur une vente
//! facturée (un avoir par retour). Numéro continu `{code}-AV{année}-{seq}`, parties et libellés
//! repris de la facture, montants = parts remboursées du retour. Figés, PDF A4. Sans TVA.
use chrono::{Datelike, Utc};
use rust_decimal::Decimal;
use serde_json::json;
use std::collections::HashMap;
use uuid::Uuid;

use crate::{
    dto::{
        common::{DEFAULT_LIMIT, MAX_LIMIT, Page},
        credit_note::{CreditNoteListParams, CreditNoteResponse},
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::credit_note::{CreditNote, CreditNoteLine},
    repositories::{
        audit_repo::{self, AuditEntry},
        credit_note_repo::{self as repo, CreditNoteFilter, NewCreditNote},
        invoice_repo, sale_repo, settings_repo,
    },
    services::{
        export_service::{self, Cell, Column, DocHeader, ExportFormat, Table},
        invoice_service::doc_party,
        report_export_service::{ExportFile, safe},
    },
    state::AppState,
};

fn not_found() -> AppError {
    AppError::NotFound("avoir introuvable".into())
}

/// Ligne retournée : numéro de ligne de vente (= ligne de facture), quantité, part remboursée.
pub struct ReturnedLine {
    pub line_no: i32,
    pub quantity: i64,
    pub amount: Decimal,
}

pub struct ReturnInfo<'a> {
    pub depot_id: Uuid,
    pub sale_return_id: Uuid,
    pub return_number: &'a str,
    pub reason: &'a str,
    pub refund_method: &'a str,
    pub total: Decimal,
    pub issued_by: Uuid,
}

/// Émet l'avoir d'un retour sur la facture `invoice_id` (vente déjà verrouillée par l'appelant).
/// Auditée `credit_note.issue`. Renvoie (id, numéro).
pub async fn issue_for_return(
    conn: &mut sqlx::PgConnection,
    invoice_id: Uuid,
    r: ReturnInfo<'_>,
    returned: &[ReturnedLine],
) -> AppResult<(Uuid, String)> {
    let invoice = invoice_repo::find(conn, invoice_id)
        .await?
        .ok_or_else(|| AppError::Internal("facture de la vente introuvable".into()))?;
    let invoice_lines = invoice_repo::lines(conn, invoice_id).await?;
    let by_no: HashMap<i32, _> = invoice_lines.iter().map(|l| (l.line_no, l)).collect();
    let mut lines = Vec::with_capacity(returned.len());
    for l in returned {
        let il = by_no
            .get(&l.line_no)
            .ok_or_else(|| AppError::Internal("ligne absente de la facture".into()))?;
        lines.push(CreditNoteLine {
            line_no: l.line_no,
            product_name: il.product_name.clone(),
            packaging_name: il.packaging_name.clone(),
            quantity: l.quantity,
            unit_price: il.unit_price,
            amount: l.amount,
        });
    }

    let currency = settings_repo::currency(conn).await?;
    let period = Utc::now().year();
    let seq = sale_repo::next_number(conn, r.depot_id, "credit_note", period).await?;
    let number = format!(
        "{}-AV{period}-{seq:06}",
        sale_repo::depot_code(conn, r.depot_id).await?
    );
    let id = repo::insert(
        conn,
        NewCreditNote {
            depot_id: r.depot_id,
            number: &number,
            invoice_id,
            sale_return_id: r.sale_return_id,
            customer_id: invoice.customer_id,
            issued_by: r.issued_by,
            seller: invoice.seller.clone(),
            buyer: invoice.buyer.clone(),
            invoice_number: &invoice.number,
            return_number: r.return_number,
            sale_number: &invoice.sale_number,
            reason: r.reason,
            refund_method: r.refund_method,
            total: r.total,
            currency_code: &currency.code,
            currency_label: &currency.label,
        },
    )
    .await?;
    for l in &lines {
        repo::insert_line(conn, id, l).await?;
    }
    audit_repo::insert(
        conn,
        AuditEntry {
            user_id: Some(r.issued_by),
            depot_id: Some(r.depot_id),
            action: "credit_note.issue",
            entity_type: "credit_note",
            entity_id: Some(id.to_string()),
            old_values: None,
            new_values: Some(json!({ "number": number, "invoice_number": invoice.number,
                                     "return_number": r.return_number, "total": r.total })),
            reason: Some(r.reason),
            ip_address: None,
        },
    )
    .await?;
    Ok((id, number))
}

pub async fn get(state: &AppState, auth: &AuthUser, id: Uuid) -> AppResult<CreditNoteResponse> {
    let mut conn = state.db.acquire().await?;
    let credit_note = repo::find(&mut conn, id).await?.ok_or_else(not_found)?;
    let lines = repo::lines(&mut conn, id).await?;
    drop(conn);
    auth.ensure_depot_access(state, credit_note.depot_id)
        .await
        .map_err(|_| not_found())?;
    Ok(CreditNoteResponse { credit_note, lines })
}

pub async fn list(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    p: CreditNoteListParams,
) -> AppResult<Page<CreditNote>> {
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
        CreditNoteFilter {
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

fn refund_label(method: &str) -> &'static str {
    match method {
        "cash" => "Remboursé en espèces",
        "credit" => "Porté au crédit du compte client",
        _ => "Remboursé hors caisse",
    }
}

/// Tableau du document (PDF A4 portrait), identique à l'instantané figé.
pub fn document(r: &CreditNoteResponse) -> Table {
    let c = &r.credit_note;
    let header = DocHeader {
        kind: "Avoir",
        number: c.number.clone(),
        meta: vec![
            ("Date", c.issued_at.format("%d/%m/%Y").to_string()),
            ("Facture", c.invoice_number.clone()),
            ("Vente", c.sale_number.clone()),
            ("Retour", c.return_number.clone()),
        ],
        seller: doc_party("Émetteur", &c.seller),
        buyer: doc_party("Client", &c.buyer),
    };
    let rows = r
        .lines
        .iter()
        .map(|l| {
            vec![
                Cell::Text(format!("{} ({})", l.product_name, l.packaging_name)),
                Cell::Int(l.quantity),
                Cell::Money(l.unit_price),
                Cell::Money(l.amount),
            ]
        })
        .collect();
    Table {
        title: format!("Avoir {}", c.number),
        subtitle: Vec::new(),
        columns: vec![
            Column {
                header: "Article",
                width_mm: 80.0,
            },
            Column {
                header: "Qté",
                width_mm: 16.0,
            },
            Column {
                header: "Prix unitaire",
                width_mm: 46.0,
            },
            Column {
                header: "Montant",
                width_mm: 44.0,
            },
        ],
        rows,
        totals: Some(vec![
            Cell::Text("Total de l'avoir".into()),
            Cell::Empty,
            Cell::Empty,
            Cell::Money(c.total),
        ]),
        summary: vec![vec![
            Cell::Text(refund_label(&c.refund_method).into()),
            Cell::Empty,
            Cell::Empty,
            Cell::Money(c.total),
        ]],
        notes: vec![
            format!("Motif du retour : {}", c.reason),
            format!(
                "{} TVA non applicable. Montants remises déduites, au prorata de la facture.",
                export_service::amounts_note(&c.currency_label)
            ),
            format!(
                "Avoir sur la facture {} émis le {} par {}. Document figé.",
                c.invoice_number,
                c.issued_at.format("%d/%m/%Y %H:%M UTC"),
                c.issued_by_name
            ),
        ],
        currency: Some(c.currency_label.clone()),
        portrait: true,
        header: Some(header),
    }
}

pub async fn pdf(state: &AppState, auth: &AuthUser, id: Uuid) -> AppResult<ExportFile> {
    let r = get(state, auth, id).await?;
    Ok(ExportFile {
        bytes: export_service::render(&document(&r), ExportFormat::Pdf)?,
        content_type: ExportFormat::Pdf.content_type(),
        filename: format!("avoir-{}.pdf", safe(&r.credit_note.number)),
    })
}
