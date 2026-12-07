//! Inventaires physiques : ouverture (un seul ouvert par dépôt), comptages par conditionnement
//! (théorique figé à chaque saisie), validation = application des écarts au stock courant
//! via `add_stock` / `remove_stock` (mouvements `inventory`), auditée.
//! Saisies idempotentes par nature (remplacement) ; validation/annulation gardées par le statut.
use chrono::{Datelike, Utc};
use rust_decimal::Decimal;
use serde_json::json;
use sqlx::PgConnection;
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

use crate::{
    dto::{
        common::{DEFAULT_LIMIT, MAX_LIMIT, Page, money, optional_text, required_text},
        inventory::{
            CancelInventory, CountRequest, InventoryLineView, InventoryListParams,
            InventoryResponse, OpenInventory,
        },
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{
        inventory::{Inventory, InventoryLine},
        stock::MovementType,
        user::Role,
    },
    repositories::{
        audit_repo::{self, AuditEntry},
        inventory_repo::{self as repo, UpsertLine},
        sale_repo, stock_repo,
    },
    services::stock_service::{self, MoveCtx, Valuation},
    state::AppState,
};

const MANAGERS: &[Role] = &[Role::Admin, Role::Superuser];
const MAX_COUNT_LINES: usize = 500;
const MAX_QTY: i64 = 10_000_000;

fn not_found() -> AppError {
    AppError::NotFound("inventaire introuvable".into())
}

fn overflow() -> AppError {
    AppError::BadRequest("quantité ou montant hors limites".into())
}

/// Verrouille un inventaire ouvert accessible (404 si dépôt non attribué, 409 si clos).
async fn lock_open(
    conn: &mut PgConnection,
    state: &AppState,
    auth: &AuthUser,
    id: Uuid,
) -> AppResult<Inventory> {
    let inv = repo::lock(conn, id).await?.ok_or_else(not_found)?;
    auth.ensure_depot_access(state, inv.depot_id)
        .await
        .map_err(|_| not_found())?;
    if inv.status != "open" {
        return Err(AppError::Conflict(format!(
            "inventaire {} déjà clos ({})",
            inv.number, inv.status
        )));
    }
    Ok(inv)
}

async fn load(conn: &mut PgConnection, id: Uuid) -> AppResult<InventoryResponse> {
    let inventory = repo::find(conn, id).await?.ok_or_else(not_found)?;
    let lines = repo::lines(conn, id)
        .await?
        .into_iter()
        .map(|line| InventoryLineView {
            difference: line.difference(),
            line,
        })
        .collect();
    Ok(InventoryResponse { inventory, lines })
}

pub async fn open(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    req: OpenInventory,
) -> AppResult<InventoryResponse> {
    auth.require_role(MANAGERS)?;
    auth.ensure_depot_access(state, depot_id).await?;
    let notes = optional_text("notes", req.notes.as_deref(), 500)?;
    let mut tx = state.db.begin().await?;
    stock_service::ensure_active_depot(&mut tx, depot_id).await?;
    let period = Utc::now().year();
    let seq = sale_repo::next_number(&mut tx, depot_id, "inventory", period).await?;
    let number = format!(
        "{}-I{period}-{seq:06}",
        sale_repo::depot_code(&mut tx, depot_id).await?
    );
    // Index unique partiel : un second inventaire ouvert sur le dépôt → 409.
    let id = repo::insert(&mut tx, depot_id, &number, notes.as_deref(), auth.id())
        .await
        .map_err(|e| match &e {
            sqlx::Error::Database(d) if d.is_unique_violation() => {
                AppError::Conflict("un inventaire est déjà ouvert sur ce dépôt".into())
            }
            _ => AppError::from(e),
        })?;
    let resp = load(&mut tx, id).await?;
    tx.commit().await?;
    Ok(resp)
}

/// Saisie de comptages (Staff autorisé sur le dépôt). Le théorique est figé à cet instant.
pub async fn count(
    state: &AppState,
    auth: &AuthUser,
    id: Uuid,
    req: CountRequest,
) -> AppResult<InventoryResponse> {
    if req.lines.is_empty() || req.lines.len() > MAX_COUNT_LINES {
        return Err(AppError::BadRequest(format!(
            "1 à {MAX_COUNT_LINES} lignes requises"
        )));
    }
    let mut seen = HashSet::new();
    for l in &req.lines {
        if !(0..=MAX_QTY).contains(&l.counted_quantity) {
            return Err(AppError::BadRequest(format!(
                "counted_quantity entre 0 et {MAX_QTY}"
            )));
        }
        money::validate_opt("unit_cost", l.unit_cost)?;
        if !seen.insert(l.packaging_id) {
            return Err(AppError::BadRequest(format!(
                "conditionnement en double : {}",
                l.packaging_id
            )));
        }
    }

    let mut tx = state.db.begin().await?;
    let inv = lock_open(&mut tx, state, auth, id).await?;
    let ids: Vec<Uuid> = req.lines.iter().map(|l| l.packaging_id).collect();
    let infos = stock_service::stockable_packagings(&mut tx, &ids).await?;
    for l in &req.lines {
        let pk = infos
            .get(&l.packaging_id)
            .ok_or_else(|| AppError::Internal("conditionnement perdu".into()))?;
        let expected = repo::current_balance(&mut tx, inv.depot_id, pk.packaging_id).await?;
        repo::upsert_line(
            &mut tx,
            UpsertLine {
                inventory_id: id,
                product_id: pk.product_id,
                packaging_id: pk.packaging_id,
                expected_quantity: expected,
                counted_quantity: l.counted_quantity,
                unit_cost: l.unit_cost,
                counted_by: auth.id(),
            },
        )
        .await?;
    }
    let resp = load(&mut tx, id).await?;
    tx.commit().await?;
    Ok(resp)
}

/// Applique les écarts : par produit (ordre déterministe), surplus d'abord (au coût saisi ou au
/// CUMP, avant que des sorties ne vident le stock), puis manquants au CUMP.
pub async fn validate(state: &AppState, auth: &AuthUser, id: Uuid) -> AppResult<InventoryResponse> {
    auth.require_role(MANAGERS)?;
    let mut tx = state.db.begin().await?;
    let inv = lock_open(&mut tx, state, auth, id).await?;
    stock_service::ensure_active_depot(&mut tx, inv.depot_id).await?;
    let lines = repo::lines(&mut tx, id).await?;
    if lines.is_empty() {
        return Err(AppError::BadRequest("aucun comptage saisi".into()));
    }
    let ids: Vec<Uuid> = lines.iter().map(|l| l.packaging_id).collect();
    // Sans contrôle « actif » : un conditionnement désactivé depuis le comptage reste corrigeable.
    let infos: HashMap<Uuid, stock_repo::PackagingInfo> =
        stock_repo::packaging_infos(&mut tx, &ids)
            .await?
            .into_iter()
            .map(|p| (p.packaging_id, p))
            .collect();

    let reference = id.to_string();
    let reason = format!("inventaire {}", inv.number);
    let ctx = MoveCtx {
        operation_id: Uuid::new_v4(),
        depot_id: inv.depot_id,
        user_id: Some(auth.id()),
        movement_type: MovementType::Inventory,
        reference_type: Some("inventory"),
        reference_id: Some(&reference),
        reason: Some(&reason),
    };
    let mut ordered: Vec<&InventoryLine> = lines.iter().filter(|l| l.difference() != 0).collect();
    ordered.sort_by_key(|l| (l.product_id, l.difference() < 0, l.packaging_id));
    let mut total = Decimal::ZERO;
    let mut values: HashMap<Uuid, Decimal> = HashMap::new();
    for l in ordered {
        let pk = infos
            .get(&l.packaging_id)
            .ok_or_else(|| AppError::Internal("conditionnement perdu".into()))?;
        let diff = l.difference();
        let ms = if diff > 0 {
            let valuation = l
                .unit_cost
                .map_or(Valuation::CurrentAverage, Valuation::PerPackage);
            stock_service::add_stock(&mut tx, &ctx, pk, diff, valuation).await?
        } else {
            stock_service::remove_stock(&mut tx, &ctx, pk, -diff).await?
        };
        let value = ms.iter().map(|m| m.value_delta).sum::<Decimal>();
        total = total.checked_add(value).ok_or_else(overflow)?;
        values.insert(l.id, value);
    }
    for l in &lines {
        let v = values.get(&l.id).copied().unwrap_or(Decimal::ZERO);
        repo::set_line_value(&mut tx, l.id, v).await?;
    }
    repo::mark_validated(&mut tx, id, auth.id(), ctx.operation_id, total).await?;
    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: Some(inv.depot_id),
            action: "inventory.validate",
            entity_type: "inventory",
            entity_id: Some(reference.clone()),
            old_values: Some(json!({ "status": "open" })),
            new_values: Some(json!({
                "status": "validated", "number": inv.number, "value_delta": total,
                "stock_operation_id": ctx.operation_id,
                "differences": lines.iter().filter(|l| l.difference() != 0)
                    .map(|l| json!({ "packaging_id": l.packaging_id, "difference": l.difference() }))
                    .collect::<Vec<_>>(),
            })),
            reason: None,
            ip_address: None,
        },
    )
    .await?;
    let resp = load(&mut tx, id).await?;
    tx.commit().await?;
    Ok(resp)
}

pub async fn cancel(
    state: &AppState,
    auth: &AuthUser,
    id: Uuid,
    req: CancelInventory,
) -> AppResult<InventoryResponse> {
    auth.require_role(MANAGERS)?;
    let reason = required_text("reason", &req.reason, 500)?;
    let mut tx = state.db.begin().await?;
    let inv = lock_open(&mut tx, state, auth, id).await?;
    repo::mark_cancelled(&mut tx, id, auth.id(), &reason).await?;
    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: Some(inv.depot_id),
            action: "inventory.cancel",
            entity_type: "inventory",
            entity_id: Some(id.to_string()),
            old_values: Some(json!({ "status": "open", "number": inv.number })),
            new_values: Some(json!({ "status": "cancelled" })),
            reason: Some(&reason),
            ip_address: None,
        },
    )
    .await?;
    let resp = load(&mut tx, id).await?;
    tx.commit().await?;
    Ok(resp)
}

pub async fn get(state: &AppState, auth: &AuthUser, id: Uuid) -> AppResult<InventoryResponse> {
    let mut conn = state.db.acquire().await?;
    let resp = load(&mut conn, id).await?;
    drop(conn);
    auth.ensure_depot_access(state, resp.inventory.depot_id)
        .await
        .map_err(|_| not_found())?;
    Ok(resp)
}

pub async fn list(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    p: InventoryListParams,
) -> AppResult<Page<Inventory>> {
    auth.ensure_depot_access(state, depot_id).await?;
    if let Some(s) = p.status.as_deref()
        && !["open", "validated", "cancelled"].contains(&s)
    {
        return Err(AppError::BadRequest(
            "status : open, validated ou cancelled".into(),
        ));
    }
    let limit = p.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let offset = p.offset.unwrap_or(0).max(0);
    let items = repo::list(&state.db, depot_id, p.status.as_deref(), limit, offset).await?;
    Ok(Page {
        items,
        limit,
        offset,
    })
}
