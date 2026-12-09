//! Commandes fournisseurs : aucun effet stock / caisse / dette. Le reliquat par ligne
//! (commandé − reçu) est tenu par les réceptions, qui sont des achats normaux liés
//! (`purchase_service::create_inner`). Ordre des verrous : commande → stock → fournisseur → caisse.
use chrono::{Datelike, Utc};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::PgConnection;
use std::collections::HashSet;
use uuid::Uuid;

use crate::{
    dto::{
        common::{DEFAULT_LIMIT, MAX_LIMIT, Page, money, optional_text, required_text},
        purchase::{CreatePurchase, CreatePurchaseLine},
        purchase_order::{
            ClosePurchaseOrder, CreatePurchaseOrder, PurchaseOrderListParams,
            PurchaseOrderResponse, ReceivePurchaseOrder,
        },
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{purchase_order::PurchaseOrder, user::Role},
    repositories::{
        audit_repo::{self, AuditEntry},
        idempotency_repo::{self, Claim},
        purchase_order_repo::{self as repo, NewLine, NewOrder, OrderFilter},
        purchase_repo, sale_repo,
    },
    services::{purchase_service, stock_service},
    state::AppState,
};

const MANAGERS: &[Role] = &[Role::Admin, Role::Superuser];
const MAX_LINES: usize = 200;
const MAX_LINE_QTY: i64 = 1_000_000;

fn overflow() -> AppError {
    AppError::BadRequest("quantité ou montant hors limites".into())
}

fn not_found() -> AppError {
    AppError::NotFound("commande introuvable".into())
}

/// Réception d'une commande : `line_ids[i]` = ligne de commande de la i-ème ligne d'achat.
pub(crate) struct OrderReceipt {
    pub order_id: Uuid,
    pub line_ids: Vec<Uuid>,
}

fn terminal(status: &str) -> Option<&'static str> {
    match status {
        "received" => Some("commande déjà entièrement reçue"),
        "closed" => Some("commande soldée"),
        "cancelled" => Some("commande annulée"),
        _ => None,
    }
}

pub async fn create(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    req: CreatePurchaseOrder,
) -> AppResult<(bool, Value)> {
    auth.require_role(MANAGERS)?;
    auth.ensure_depot_access(state, depot_id).await?;
    let key = req.idempotency_key.trim();
    if !(8..=100).contains(&key.len()) {
        return Err(AppError::BadRequest(
            "idempotency_key : 8 à 100 caractères".into(),
        ));
    }
    if req.lines.is_empty() || req.lines.len() > MAX_LINES {
        return Err(AppError::BadRequest(format!(
            "1 à {MAX_LINES} lignes requises"
        )));
    }
    let mut seen = HashSet::with_capacity(req.lines.len());
    let mut costs = Vec::with_capacity(req.lines.len());
    let mut total = Decimal::ZERO;
    for l in &req.lines {
        if !seen.insert(l.packaging_id) {
            return Err(AppError::BadRequest(
                "un conditionnement ne peut figurer qu'une fois par commande".into(),
            ));
        }
        if !(1..=MAX_LINE_QTY).contains(&l.quantity) {
            return Err(AppError::BadRequest(format!(
                "quantité entre 1 et {MAX_LINE_QTY}"
            )));
        }
        let cost = money::validate("unit_cost", l.unit_cost)?;
        let lt = purchase_service::line_total(cost, l.quantity)?;
        total = total.checked_add(lt).ok_or_else(overflow)?;
        costs.push((cost, lt));
    }
    let notes = optional_text("notes", req.notes.as_deref(), 500)?;

    let request = json!({ "depot_id": depot_id, "body": &req });
    let mut tx = state.db.begin().await?;
    match idempotency_repo::claim(&mut tx, auth.id(), key, "purchase_order.create", &request)
        .await?
    {
        Claim::New => {}
        Claim::Replay(Some(stored)) => return Ok((false, stored)),
        Claim::Replay(None) => {
            return Err(AppError::Conflict(
                "idempotency_key déjà utilisée pour une autre requête".into(),
            ));
        }
    }
    stock_service::ensure_active_depot(&mut tx, depot_id).await?;
    let supplier = purchase_repo::find_supplier(&mut tx, req.supplier_id)
        .await?
        .ok_or_else(|| {
            AppError::BadRequest(format!("fournisseur inconnu : {}", req.supplier_id))
        })?;
    if !supplier.is_active {
        return Err(AppError::BadRequest(format!(
            "fournisseur inactif : {}",
            supplier.name
        )));
    }
    let ids: Vec<Uuid> = req.lines.iter().map(|l| l.packaging_id).collect();
    let infos = stock_service::stockable_packagings(&mut tx, &ids).await?;

    let period = Utc::now().year();
    let seq = sale_repo::next_number(&mut tx, depot_id, "purchase_order", period).await?;
    let number = format!(
        "{}-BC{period}-{seq:06}",
        sale_repo::depot_code(&mut tx, depot_id).await?
    );
    let order_id = repo::insert_order(
        &mut tx,
        NewOrder {
            depot_id,
            number: &number,
            supplier_id: supplier.id,
            expected_date: req.expected_date,
            total,
            notes: notes.as_deref(),
            user_id: auth.id(),
        },
    )
    .await?;
    for (i, (l, (unit_cost, line_total))) in req.lines.iter().zip(costs).enumerate() {
        let pk = infos
            .get(&l.packaging_id)
            .ok_or_else(|| AppError::Internal("conditionnement perdu".into()))?;
        repo::insert_line(
            &mut tx,
            NewLine {
                purchase_order_id: order_id,
                line_no: i32::try_from(i + 1).map_err(|_| overflow())?,
                product_id: pk.product_id,
                packaging_id: pk.packaging_id,
                quantity: l.quantity,
                unit_cost,
                line_total,
            },
        )
        .await?;
    }
    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: Some(depot_id),
            action: "purchase_order.create",
            entity_type: "purchase_order",
            entity_id: Some(order_id.to_string()),
            old_values: None,
            new_values: Some(json!({
                "number": number, "supplier_id": supplier.id, "total": total,
                "expected_date": req.expected_date,
            })),
            reason: None,
            ip_address: None,
        },
    )
    .await?;
    let response = serde_json::to_value(load(&mut tx, order_id).await?)
        .map_err(|e| AppError::Internal(format!("sérialisation commande : {e}")))?;
    idempotency_repo::store_response(&mut tx, auth.id(), key, &response).await?;
    tx.commit().await?;
    Ok((true, response))
}

async fn load(conn: &mut PgConnection, id: Uuid) -> AppResult<PurchaseOrderResponse> {
    let order = repo::find(conn, id).await?.ok_or_else(not_found)?;
    Ok(PurchaseOrderResponse {
        lines: repo::lines(conn, id).await?,
        receipts: repo::receipts(conn, id).await?,
        order,
    })
}

pub async fn get(state: &AppState, auth: &AuthUser, id: Uuid) -> AppResult<PurchaseOrderResponse> {
    auth.require_role(MANAGERS)?;
    let mut conn = state.db.acquire().await?;
    let resp = load(&mut conn, id).await?;
    drop(conn);
    // 404 plutôt que 403 : ne pas révéler l'existence d'une commande d'un autre dépôt.
    auth.ensure_depot_access(state, resp.order.depot_id)
        .await
        .map_err(|_| not_found())?;
    Ok(resp)
}

pub async fn list(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    p: PurchaseOrderListParams,
) -> AppResult<Page<PurchaseOrder>> {
    auth.require_role(MANAGERS)?;
    auth.ensure_depot_access(state, depot_id).await?;
    let limit = p.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let offset = p.offset.unwrap_or(0).max(0);
    let items = repo::list(
        &state.db,
        OrderFilter {
            depot_id,
            from: p.from,
            to: p.to,
            status: p.status.map(|s| s.as_str()),
            supplier_id: p.supplier_id,
            q: p.q
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| s.chars().take(100).collect()),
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

/// Réception (Admin/Superuser) : achat normal (stock, dette, caisse, emballages) lié à la
/// commande, quantités ≤ reliquat. Idempotente (clé de l'achat).
pub async fn receive(
    state: &AppState,
    auth: &AuthUser,
    id: Uuid,
    req: ReceivePurchaseOrder,
) -> AppResult<(bool, Value)> {
    let order = get(state, auth, id).await?;
    if req.lines.is_empty() || req.lines.len() > MAX_LINES {
        return Err(AppError::BadRequest(format!(
            "1 à {MAX_LINES} lignes requises"
        )));
    }
    let mut seen = HashSet::with_capacity(req.lines.len());
    let mut lines = Vec::with_capacity(req.lines.len());
    for l in &req.lines {
        if !seen.insert(l.order_line_id) {
            return Err(AppError::BadRequest(
                "une ligne de commande ne peut figurer qu'une fois par réception".into(),
            ));
        }
        let ol = order
            .lines
            .iter()
            .find(|ol| ol.id == l.order_line_id)
            .ok_or_else(|| {
                AppError::BadRequest(format!(
                    "ligne absente de la commande : {}",
                    l.order_line_id
                ))
            })?;
        lines.push(CreatePurchaseLine {
            packaging_id: ol.packaging_id,
            quantity: l.quantity,
            unit_cost: l.unit_cost,
        });
    }
    let purchase = CreatePurchase {
        idempotency_key: req.idempotency_key,
        supplier_id: order.order.supplier_id,
        supplier_reference: req.supplier_reference,
        lines,
        payments: req.payments,
        notes: req.notes,
        containers_returned: req.containers_returned,
    };
    let receipt = OrderReceipt {
        order_id: id,
        line_ids: req.lines.iter().map(|l| l.order_line_id).collect(),
    };
    purchase_service::create_inner(state, auth, order.order.depot_id, purchase, Some(&receipt))
        .await
}

/// Verrouille la commande et contrôle la réception : même dépôt et fournisseur, commande en
/// cours, lignes de cette commande (même conditionnement), quantités ≤ reliquat.
pub(crate) async fn lock_for_receipt(
    conn: &mut PgConnection,
    r: &OrderReceipt,
    depot_id: Uuid,
    supplier_id: Uuid,
    lines: &[CreatePurchaseLine],
) -> AppResult<()> {
    let o = repo::lock(conn, r.order_id).await?.ok_or_else(not_found)?;
    if o.depot_id != depot_id {
        return Err(not_found());
    }
    if let Some(msg) = terminal(&o.status) {
        return Err(AppError::Conflict(format!("{} : {msg}", o.number)));
    }
    if o.supplier_id != supplier_id || r.line_ids.len() != lines.len() {
        return Err(AppError::Internal(
            "réception incohérente avec la commande".into(),
        ));
    }
    let order_lines = repo::lines(conn, r.order_id).await?;
    for (line_id, l) in r.line_ids.iter().zip(lines) {
        let ol = order_lines
            .iter()
            .find(|ol| ol.id == *line_id && ol.packaging_id == l.packaging_id)
            .ok_or_else(|| {
                AppError::BadRequest(format!("ligne absente de la commande : {line_id}"))
            })?;
        if l.quantity > ol.remaining_quantity {
            return Err(AppError::BadRequest(format!(
                "{} ({}) : {} reçus pour un reste à livrer de {}",
                ol.product_name, ol.packaging_name, l.quantity, ol.remaining_quantity
            )));
        }
    }
    Ok(())
}

/// Incrémente le reçu des lignes (commande verrouillée) puis recalcule le statut.
pub(crate) async fn record_receipt(
    conn: &mut PgConnection,
    r: &OrderReceipt,
    lines: &[CreatePurchaseLine],
) -> AppResult<()> {
    for (line_id, l) in r.line_ids.iter().zip(lines) {
        if repo::add_received(conn, r.order_id, *line_id, l.quantity).await? != 1 {
            return Err(AppError::BadRequest(format!(
                "reste à livrer insuffisant : {line_id}"
            )));
        }
    }
    repo::refresh_status(conn, r.order_id).await?;
    Ok(())
}

/// Fin anticipée d'une commande : solde (reliquat abandonné, après une réception) ou annulation
/// (rien reçu). Admin/Superuser, motif obligatoire, auditée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Finish {
    Close,
    Cancel,
}

pub async fn finish(
    state: &AppState,
    auth: &AuthUser,
    id: Uuid,
    req: ClosePurchaseOrder,
    action: Finish,
) -> AppResult<PurchaseOrderResponse> {
    auth.require_role(MANAGERS)?;
    let reason = required_text("reason", &req.reason, 500)?;
    let mut tx = state.db.begin().await?;
    let o = repo::lock(&mut tx, id).await?.ok_or_else(not_found)?;
    auth.ensure_depot_access(state, o.depot_id)
        .await
        .map_err(|_| not_found())?;
    let (allowed, status, audit_action, refusal) = match action {
        Finish::Close => (
            "partially_received",
            "closed",
            "purchase_order.close",
            "seule une commande partiellement reçue peut être soldée (annulez-la si rien n'est reçu)",
        ),
        Finish::Cancel => (
            "open",
            "cancelled",
            "purchase_order.cancel",
            "seule une commande sans réception peut être annulée (soldez-la sinon)",
        ),
    };
    if o.status != allowed {
        let msg = terminal(&o.status).unwrap_or(refusal);
        return Err(AppError::Conflict(format!("{} : {msg}", o.number)));
    }
    repo::mark_closed(&mut tx, id, status, auth.id(), &reason).await?;
    let resp = load(&mut tx, id).await?;
    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: Some(o.depot_id),
            action: audit_action,
            entity_type: "purchase_order",
            entity_id: Some(id.to_string()),
            old_values: Some(json!({ "status": o.status, "number": o.number })),
            new_values: Some(json!({
                "status": status,
                "remaining": resp.lines.iter()
                    .filter(|l| l.remaining_quantity > 0)
                    .map(|l| json!({ "line_no": l.line_no, "remaining_quantity": l.remaining_quantity }))
                    .collect::<Vec<_>>(),
            })),
            reason: Some(&reason),
            ip_address: None,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(resp)
}
