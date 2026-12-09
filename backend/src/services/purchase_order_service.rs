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
        common::{DEFAULT_LIMIT, MAX_LIMIT, Page, money, optional_text},
        purchase_order::{CreatePurchaseOrder, PurchaseOrderListParams, PurchaseOrderResponse},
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
