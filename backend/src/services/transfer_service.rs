//! Transferts de stock entre dépôts (immédiats) : une transaction sort le stock du dépôt source
//! (déconditionnement compris, valeur au CUMP) et l'entre au dépôt destination dans le même
//! conditionnement, pour la valeur exacte sortie : la valeur totale du stock est conservée.
use chrono::{Datelike, Utc};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    dto::{
        common::{DEFAULT_LIMIT, MAX_LIMIT, Page, optional_text},
        transfer::{CreateTransfer, TransferDirection, TransferListParams, TransferResponse},
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{stock::MovementType, transfer::Transfer, user::Role},
    repositories::{
        audit_repo::{self, AuditEntry},
        idempotency_repo::{self, Claim},
        sale_repo, stock_repo,
        transfer_repo::{self as repo, NewLine, NewTransfer, TransferFilter},
    },
    services::stock_service::{self, MoveCtx, Valuation},
    state::AppState,
};

const TRANSFERRERS: &[Role] = &[Role::Admin, Role::Superuser];
const MAX_LINES: usize = 200;
const MAX_LINE_QTY: i64 = 1_000_000;

fn overflow() -> AppError {
    AppError::BadRequest("quantité ou montant hors limites".into())
}

fn not_found() -> AppError {
    AppError::NotFound("transfert introuvable".into())
}

pub async fn create(
    state: &AppState,
    auth: &AuthUser,
    source: Uuid,
    req: CreateTransfer,
) -> AppResult<(bool, Value)> {
    auth.require_role(TRANSFERRERS)?;
    let dest = req.dest_depot_id;
    if dest == source {
        return Err(AppError::BadRequest(
            "dépôts source et destination identiques".into(),
        ));
    }
    auth.ensure_depot_access(state, source).await?;
    auth.ensure_depot_access(state, dest).await?;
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
    if req
        .lines
        .iter()
        .any(|l| !(1..=MAX_LINE_QTY).contains(&l.quantity))
    {
        return Err(AppError::BadRequest(format!(
            "quantité entre 1 et {MAX_LINE_QTY}"
        )));
    }
    let notes = optional_text("notes", req.notes.as_deref(), 500)?;

    let request = json!({ "depot_id": source, "body": &req });
    let mut tx = state.db.begin().await?;
    match idempotency_repo::claim(&mut tx, auth.id(), key, "stock.transfer", &request).await? {
        Claim::New => {}
        Claim::Replay(Some(stored)) => return Ok((false, stored)),
        Claim::Replay(None) => {
            return Err(AppError::Conflict(
                "idempotency_key déjà utilisée pour une autre requête".into(),
            ));
        }
    }
    stock_service::ensure_active_depot(&mut tx, source).await?;
    stock_service::ensure_active_depot(&mut tx, dest).await?;
    let ids: Vec<Uuid> = req.lines.iter().map(|l| l.packaging_id).collect();
    let infos = stock_service::stockable_packagings(&mut tx, &ids).await?;

    let period = Utc::now().year();
    let seq = sale_repo::next_number(&mut tx, source, "transfer", period).await?;
    let number = format!(
        "{}-T{period}-{seq:06}",
        sale_repo::depot_code(&mut tx, source).await?
    );
    let operation_id = Uuid::new_v4();
    let transfer_id = repo::insert(
        &mut tx,
        NewTransfer {
            number: &number,
            source_depot_id: source,
            dest_depot_id: dest,
            user_id: auth.id(),
            stock_operation_id: operation_id,
            notes: notes.as_deref(),
        },
    )
    .await?;

    let reference = transfer_id.to_string();
    let ctx = |depot_id, movement_type| MoveCtx {
        operation_id,
        depot_id,
        user_id: Some(auth.id()),
        movement_type,
        reference_type: Some("transfer"),
        reference_id: Some(&reference),
        reason: None,
    };
    let out_ctx = ctx(source, MovementType::TransferOut);
    let in_ctx = ctx(dest, MovementType::TransferIn);

    let mut order = Vec::with_capacity(req.lines.len());
    for (i, l) in req.lines.iter().enumerate() {
        let pk = infos
            .get(&l.packaging_id)
            .ok_or_else(|| AppError::Internal("conditionnement perdu".into()))?;
        let line_no = i32::try_from(i + 1).map_err(|_| overflow())?;
        order.push((pk, line_no, l.quantity));
    }
    order.sort_by_key(|(pk, line_no, _)| (pk.product_id, *line_no));
    // Verrous : par produit, puis les deux dépôts dans l'ordre de leurs ids → deux transferts
    // croisés (A→B et B→A) ne peuvent pas s'interbloquer.
    let (first, second) = if source < dest {
        (source, dest)
    } else {
        (dest, source)
    };
    let mut total_value = Decimal::ZERO;
    for (pk, line_no, quantity) in order {
        stock_repo::lock_item(&mut tx, first, pk.product_id).await?;
        stock_repo::lock_item(&mut tx, second, pk.product_id).await?;
        let out = stock_service::remove_stock(&mut tx, &out_ctx, pk, quantity).await?;
        let value = -out.iter().map(|m| m.value_delta).sum::<Decimal>();
        stock_service::add_stock(&mut tx, &in_ctx, pk, quantity, Valuation::Total(value)).await?;
        total_value = total_value.checked_add(value).ok_or_else(overflow)?;
        repo::insert_line(
            &mut tx,
            NewLine {
                transfer_id,
                line_no,
                product_id: pk.product_id,
                packaging_id: pk.packaging_id,
                quantity,
                quantity_base: quantity
                    .checked_mul(i64::from(pk.units_per_package))
                    .ok_or_else(overflow)?,
                value,
            },
        )
        .await?;
    }
    repo::set_total_value(&mut tx, transfer_id, total_value).await?;

    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: Some(source),
            action: "stock.transfer",
            entity_type: "stock_transfer",
            entity_id: Some(reference.clone()),
            old_values: None,
            new_values: Some(json!({
                "number": number, "dest_depot_id": dest, "total_value": total_value,
                "lines": &req.lines, "stock_operation_id": operation_id,
            })),
            reason: None,
            ip_address: None,
        },
    )
    .await?;
    let response = serde_json::to_value(load(&mut tx, transfer_id).await?)
        .map_err(|e| AppError::Internal(format!("sérialisation transfert : {e}")))?;
    idempotency_repo::store_response(&mut tx, auth.id(), key, &response).await?;
    tx.commit().await?;
    Ok((true, response))
}

async fn load(conn: &mut PgConnection, id: Uuid) -> AppResult<TransferResponse> {
    let transfer = repo::find(conn, id).await?.ok_or_else(not_found)?;
    Ok(TransferResponse {
        lines: repo::lines(conn, id).await?,
        transfer,
    })
}

/// Visible depuis le dépôt source ou destination (404 sinon, sans révéler l'existence).
pub async fn get(state: &AppState, auth: &AuthUser, id: Uuid) -> AppResult<TransferResponse> {
    let mut conn = state.db.acquire().await?;
    let resp = load(&mut conn, id).await?;
    drop(conn);
    let t = &resp.transfer;
    if auth
        .ensure_depot_access(state, t.source_depot_id)
        .await
        .is_err()
        && auth
            .ensure_depot_access(state, t.dest_depot_id)
            .await
            .is_err()
    {
        return Err(not_found());
    }
    Ok(resp)
}

pub async fn list(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    p: TransferListParams,
) -> AppResult<Page<Transfer>> {
    auth.ensure_depot_access(state, depot_id).await?;
    let limit = p.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let offset = p.offset.unwrap_or(0).max(0);
    let items = repo::list(
        &state.db,
        TransferFilter {
            depot_id,
            outgoing: p.direction != Some(TransferDirection::Incoming),
            incoming: p.direction != Some(TransferDirection::Outgoing),
            from: p.from,
            to: p.to,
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
