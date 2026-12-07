//! Stock par dépôt. `add_stock` / `remove_stock` sont les primitives transactionnelles
//! réutilisées par les ventes, réceptions, transferts : toujours appelées dans une
//! `sqlx::Transaction`, elles verrouillent (dépôt, produit) et journalisent les mouvements.
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::PgConnection;
use std::collections::HashMap;
use uuid::Uuid;

use crate::{
    dto::{
        common::{DEFAULT_LIMIT, MAX_LIMIT, Page, like_pattern, money, required_text},
        stock::{
            AdjustmentRequest, MovementListParams, StockListParams, StockView, ThresholdRequest,
        },
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{
        stock::{BalanceRow, Movement, MovementType, StockItemRow},
        user::Role,
    },
    repositories::{
        audit_repo::{self, AuditEntry},
        idempotency_repo::{self, Claim},
        stock_repo::{self as repo, NewMovement, PackagingInfo},
    },
    services::unpack::{self, Bal, PlanError},
    state::AppState,
};

const STOCK_WRITERS: &[Role] = &[Role::Admin, Role::Superuser];
const MAX_LINES: usize = 200;
const MAX_LINE_QTY: i64 = 1_000_000;

fn overflow() -> AppError {
    AppError::BadRequest("quantité ou montant hors limites".into())
}

/// Contexte commun aux mouvements d'une opération.
pub struct MoveCtx<'a> {
    pub operation_id: Uuid,
    pub depot_id: Uuid,
    pub user_id: Option<Uuid>,
    pub movement_type: MovementType,
    pub reference_type: Option<&'a str>,
    pub reference_id: Option<&'a str>,
    pub reason: Option<&'a str>,
}

/// Une ligne de mouvement : variation signée d'un conditionnement.
struct Delta {
    packaging_id: Uuid,
    movement_type: MovementType,
    quantity: i64,
    quantity_base: i64,
    value_delta: Decimal,
}

impl Delta {
    fn unpack(packaging_id: Uuid, quantity: i64, quantity_base: i64) -> Self {
        Self {
            packaging_id,
            movement_type: MovementType::Unpack,
            quantity,
            quantity_base,
            value_delta: Decimal::ZERO,
        }
    }
}

impl MoveCtx<'_> {
    /// Met à jour le solde du conditionnement et journalise le mouvement.
    async fn record(
        &self,
        conn: &mut PgConnection,
        product_id: Uuid,
        d: Delta,
    ) -> AppResult<Movement> {
        repo::add_balance(conn, self.depot_id, product_id, d.packaging_id, d.quantity).await?;
        Ok(repo::insert_movement(
            conn,
            NewMovement {
                operation_id: self.operation_id,
                depot_id: self.depot_id,
                product_id,
                packaging_id: d.packaging_id,
                movement_type: d.movement_type.as_str(),
                quantity: d.quantity,
                quantity_base: d.quantity_base,
                value_delta: d.value_delta,
                reference_type: self.reference_type,
                reference_id: self.reference_id,
                user_id: self.user_id,
                reason: self.reason,
            },
        )
        .await?)
    }
}

fn factor(p: &PackagingInfo) -> i64 {
    i64::from(p.units_per_package)
}

/// Valorisation d'une entrée de stock.
#[derive(Debug, Clone, Copy)]
pub enum Valuation {
    /// Coût d'achat d'un conditionnement : valeur ajoutée exacte = coût × qty.
    PerPackage(Decimal),
    /// Valeur totale exacte (ex. retour au coût d'origine d'une vente annulée).
    Total(Decimal),
    /// Au CUMP courant (0 si stock vide).
    CurrentAverage,
}

/// Entrée de `qty` conditionnements, valorisée selon `valuation`.
pub async fn add_stock(
    conn: &mut PgConnection,
    ctx: &MoveCtx<'_>,
    pk: &PackagingInfo,
    qty: i64,
    valuation: Valuation,
) -> AppResult<Vec<Movement>> {
    if qty <= 0 {
        return Err(AppError::BadRequest("quantité d'entrée invalide".into()));
    }
    let (q, v) = repo::lock_item(conn, ctx.depot_id, pk.product_id).await?;
    let qb = qty.checked_mul(factor(pk)).ok_or_else(overflow)?;
    let value_delta = match valuation {
        Valuation::PerPackage(c) => c.checked_mul(Decimal::from(qty)).ok_or_else(overflow)?,
        Valuation::Total(t) if t.is_sign_negative() && !t.is_zero() => {
            return Err(AppError::Internal("valorisation négative".into()));
        }
        Valuation::Total(t) => t,
        Valuation::CurrentAverage if q > 0 => v
            .checked_mul(Decimal::from(qb))
            .and_then(|x| x.checked_div(Decimal::from(q)))
            .ok_or_else(overflow)?,
        Valuation::CurrentAverage => Decimal::ZERO,
    };
    let m = ctx
        .record(
            conn,
            pk.product_id,
            Delta {
                packaging_id: pk.packaging_id,
                movement_type: ctx.movement_type,
                quantity: qty,
                quantity_base: qb,
                value_delta,
            },
        )
        .await?;
    let new_q = q.checked_add(qb).ok_or_else(overflow)?;
    let new_v = v.checked_add(value_delta).ok_or_else(overflow)?;
    repo::set_item_totals(conn, ctx.depot_id, pk.product_id, new_q, new_v).await?;
    Ok(vec![m])
}

/// Sortie de `qty` conditionnements, avec déconditionnement automatique des conditionnements
/// supérieurs dans la même transaction. Stock insuffisant → `InsufficientStock` (HTTP 400).
/// La valeur sortie est au CUMP ; la dernière unité emporte exactement la valeur restante.
pub async fn remove_stock(
    conn: &mut PgConnection,
    ctx: &MoveCtx<'_>,
    pk: &PackagingInfo,
    qty: i64,
) -> AppResult<Vec<Movement>> {
    if qty <= 0 {
        return Err(AppError::BadRequest("quantité de sortie invalide".into()));
    }
    let (q, v) = repo::lock_item(conn, ctx.depot_id, pk.product_id).await?;
    let balances = repo::balances_tx(conn, ctx.depot_id, pk.product_id).await?;
    let bals: Vec<Bal> = balances
        .iter()
        .map(|b| Bal {
            packaging_id: b.packaging_id,
            factor: i64::from(b.units_per_package),
            is_base: b.is_base,
            quantity: b.quantity,
        })
        .collect();
    let base_id = balances
        .iter()
        .find(|b| b.is_base)
        .map(|b| b.packaging_id)
        .ok_or_else(|| AppError::Internal("produit sans unité de base".into()))?;

    let ops = unpack::plan(&bals, pk.packaging_id, qty).map_err(|e| match e {
        PlanError::Insufficient {
            requested_base,
            available_base,
        } => AppError::InsufficientStock(format!(
            "stock insuffisant : {requested_base} unités demandées, {available_base} disponibles"
        )),
        PlanError::UnknownPackaging => AppError::BadRequest("conditionnement inconnu".into()),
        PlanError::Overflow => overflow(),
    })?;

    let f = factor(pk);
    let mut movements = Vec::with_capacity(ops.len() * 3 + 1);
    for op in &ops {
        let out_base = op.count.checked_mul(op.from_factor).ok_or_else(overflow)?;
        let in_base = op.into_target.checked_mul(f).ok_or_else(overflow)?;
        movements.push(
            ctx.record(
                conn,
                pk.product_id,
                Delta::unpack(op.from, -op.count, -out_base),
            )
            .await?,
        );
        movements.push(
            ctx.record(
                conn,
                pk.product_id,
                Delta::unpack(pk.packaging_id, op.into_target, in_base),
            )
            .await?,
        );
        if op.into_base > 0 {
            movements.push(
                ctx.record(
                    conn,
                    pk.product_id,
                    Delta::unpack(base_id, op.into_base, op.into_base),
                )
                .await?,
            );
        }
    }

    let qb = qty.checked_mul(f).ok_or_else(overflow)?;
    let value_out = if qb >= q {
        v
    } else {
        v.checked_mul(Decimal::from(qb))
            .and_then(|x| x.checked_div(Decimal::from(q)))
            .ok_or_else(overflow)?
    };
    movements.push(
        ctx.record(
            conn,
            pk.product_id,
            Delta {
                packaging_id: pk.packaging_id,
                movement_type: ctx.movement_type,
                quantity: -qty,
                quantity_base: -qb,
                value_delta: -value_out,
            },
        )
        .await?,
    );
    let new_q = q.checked_sub(qb).ok_or_else(overflow)?;
    let new_v = v.checked_sub(value_out).ok_or_else(overflow)?;
    repo::set_item_totals(conn, ctx.depot_id, pk.product_id, new_q, new_v).await?;
    Ok(movements)
}

fn view(item: StockItemRow, balances: Vec<BalanceRow>) -> StockView {
    let avg_cost = (item.quantity_base > 0)
        .then(|| {
            item.stock_value
                .checked_div(Decimal::from(item.quantity_base))
        })
        .flatten()
        .map(|d| d.normalize());
    let is_low = item
        .min_quantity_base
        .is_some_and(|min| item.quantity_base <= min);
    StockView {
        depot_id: item.depot_id,
        product_id: item.product_id,
        sku: item.sku,
        name: item.name,
        quantity_base: item.quantity_base,
        balances: balances.into_iter().map(Into::into).collect(),
        stock_value: item.stock_value.normalize(),
        avg_cost,
        min_quantity_base: item.min_quantity_base,
        is_low,
        updated_at: item.updated_at,
    }
}

async fn view_tx(
    conn: &mut PgConnection,
    depot_id: Uuid,
    product_id: Uuid,
) -> AppResult<StockView> {
    let item = repo::item_tx(conn, depot_id, product_id).await?;
    let mut balances: Vec<BalanceRow> = repo::balances_tx(conn, depot_id, product_id)
        .await?
        .into_iter()
        .filter(|b| b.quantity > 0)
        .collect();
    balances.reverse(); // du plus grand au plus petit
    Ok(view(item, balances))
}

pub async fn ensure_active_depot(conn: &mut PgConnection, depot_id: Uuid) -> AppResult<()> {
    match repo::depot_is_active(conn, depot_id).await? {
        None => Err(AppError::NotFound("dépôt introuvable".into())),
        Some(false) => Err(AppError::BadRequest("dépôt désactivé".into())),
        Some(true) => Ok(()),
    }
}

/// Charge et contrôle les conditionnements (actifs, produit actif et stocké).
pub async fn stockable_packagings(
    conn: &mut PgConnection,
    ids: &[Uuid],
) -> AppResult<HashMap<Uuid, PackagingInfo>> {
    let infos: HashMap<Uuid, PackagingInfo> = repo::packaging_infos(conn, ids)
        .await?
        .into_iter()
        .map(|p| (p.packaging_id, p))
        .collect();
    for id in ids {
        let p = infos
            .get(id)
            .ok_or_else(|| AppError::BadRequest(format!("conditionnement inconnu : {id}")))?;
        if !p.track_stock {
            return Err(AppError::BadRequest(format!(
                "produit non stocké (service) : {id}"
            )));
        }
        if !p.packaging_active || !p.product_active {
            return Err(AppError::BadRequest(format!(
                "conditionnement ou produit inactif : {id}"
            )));
        }
    }
    Ok(infos)
}

// ----------------------------- Cas d'usage HTTP -----------------------------

pub async fn list(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    p: StockListParams,
) -> AppResult<Page<StockView>> {
    auth.ensure_depot_access(state, depot_id).await?;
    let limit = p.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let offset = p.offset.unwrap_or(0).max(0);
    let like = p
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| like_pattern(&s.chars().take(100).collect::<String>()));
    let items = repo::list_items(
        &state.db,
        depot_id,
        p.product_id,
        like.as_deref(),
        p.low_only,
        limit,
        offset,
    )
    .await?;
    let ids: Vec<Uuid> = items.iter().map(|i| i.product_id).collect();
    let mut by_product: HashMap<Uuid, Vec<BalanceRow>> = HashMap::new();
    for b in repo::balances_for(&state.db, depot_id, &ids).await? {
        by_product.entry(b.product_id).or_default().push(b);
    }
    let items = items
        .into_iter()
        .map(|i| {
            let b = by_product.remove(&i.product_id).unwrap_or_default();
            view(i, b)
        })
        .collect();
    Ok(Page {
        items,
        limit,
        offset,
    })
}

pub async fn movements(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    p: MovementListParams,
) -> AppResult<Page<Movement>> {
    auth.ensure_depot_access(state, depot_id).await?;
    let limit = p.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let offset = p.offset.unwrap_or(0).max(0);
    let items = repo::list_movements(&state.db, depot_id, p.product_id, limit, offset).await?;
    Ok(Page {
        items,
        limit,
        offset,
    })
}

pub async fn adjust(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    req: AdjustmentRequest,
) -> AppResult<Value> {
    auth.require_role(STOCK_WRITERS)?;
    auth.ensure_depot_access(state, depot_id).await?;

    let key = req.idempotency_key.trim();
    if !(8..=100).contains(&key.len()) {
        return Err(AppError::BadRequest(
            "idempotency_key : 8 à 100 caractères".into(),
        ));
    }
    let reason = required_text("reason", &req.reason, 255)?;
    if req.lines.is_empty() || req.lines.len() > MAX_LINES {
        return Err(AppError::BadRequest(format!(
            "1 à {MAX_LINES} lignes requises"
        )));
    }
    for l in &req.lines {
        if l.quantity == 0 || l.quantity.abs() > MAX_LINE_QTY {
            return Err(AppError::BadRequest(format!(
                "quantité non nulle et ≤ {MAX_LINE_QTY} en valeur absolue"
            )));
        }
        if l.unit_cost.is_some() && l.quantity < 0 {
            return Err(AppError::BadRequest("unit_cost réservé aux entrées".into()));
        }
        money::validate_opt("unit_cost", l.unit_cost)?;
    }

    let request = json!({ "depot_id": depot_id, "body": &req });
    let mut tx = state.db.begin().await?;
    match idempotency_repo::claim(&mut tx, auth.id(), key, "stock.adjust", &request).await? {
        Claim::New => {}
        Claim::Replay(Some(stored)) => return Ok(stored),
        Claim::Replay(None) => {
            return Err(AppError::Conflict(
                "idempotency_key déjà utilisée pour une autre requête".into(),
            ));
        }
    }
    ensure_active_depot(&mut tx, depot_id).await?;

    let ids: Vec<Uuid> = req.lines.iter().map(|l| l.packaging_id).collect();
    let infos = stockable_packagings(&mut tx, &ids).await?;

    // Ordre de verrouillage déterministe (par produit) : évite les interblocages.
    let mut lines: Vec<_> = req.lines.iter().collect();
    lines.sort_by_key(|l| infos.get(&l.packaging_id).map(|p| p.product_id));

    let ctx = MoveCtx {
        operation_id: Uuid::new_v4(),
        depot_id,
        user_id: Some(auth.id()),
        movement_type: MovementType::Adjustment,
        reference_type: Some("adjustment"),
        reference_id: None,
        reason: Some(&reason),
    };
    let mut all = Vec::new();
    let mut products = Vec::new();
    for l in lines {
        let pk = infos
            .get(&l.packaging_id)
            .ok_or_else(|| AppError::Internal("conditionnement perdu".into()))?;
        let cost = money::validate_opt("unit_cost", l.unit_cost)?;
        let ms = if l.quantity > 0 {
            let valuation = cost.map_or(Valuation::CurrentAverage, Valuation::PerPackage);
            add_stock(&mut tx, &ctx, pk, l.quantity, valuation).await?
        } else {
            remove_stock(&mut tx, &ctx, pk, -l.quantity).await?
        };
        all.extend(ms);
        if !products.contains(&pk.product_id) {
            products.push(pk.product_id);
        }
    }

    let mut stock = Vec::with_capacity(products.len());
    for p in &products {
        stock.push(view_tx(&mut tx, depot_id, *p).await?);
    }
    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: Some(depot_id),
            action: "stock.adjust",
            entity_type: "stock_operation",
            entity_id: Some(ctx.operation_id.to_string()),
            old_values: None,
            new_values: Some(json!({ "lines": &req.lines })),
            reason: Some(&reason),
            ip_address: None,
        },
    )
    .await?;

    let response = json!({ "operation_id": ctx.operation_id, "movements": all, "stock": stock });
    idempotency_repo::store_response(&mut tx, auth.id(), key, &response).await?;
    tx.commit().await?;
    Ok(response)
}

pub async fn set_threshold(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    product_id: Uuid,
    req: ThresholdRequest,
) -> AppResult<StockView> {
    auth.require_role(STOCK_WRITERS)?;
    auth.ensure_depot_access(state, depot_id).await?;
    if req.min_quantity_base.is_some_and(|m| m < 0) {
        return Err(AppError::BadRequest(
            "min_quantity_base doit être ≥ 0".into(),
        ));
    }
    let mut tx = state.db.begin().await?;
    ensure_active_depot(&mut tx, depot_id).await?;
    let tracked: Option<bool> =
        sqlx::query_scalar("SELECT track_stock FROM products WHERE id = $1")
            .bind(product_id)
            .fetch_optional(&mut *tx)
            .await?;
    match tracked {
        None => return Err(AppError::NotFound("produit introuvable".into())),
        Some(false) => return Err(AppError::BadRequest("produit non stocké (service)".into())),
        Some(true) => {}
    }
    repo::lock_item(&mut tx, depot_id, product_id).await?;
    let old = repo::item_tx(&mut tx, depot_id, product_id)
        .await?
        .min_quantity_base;
    repo::set_threshold(&mut tx, depot_id, product_id, req.min_quantity_base).await?;
    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: Some(depot_id),
            action: "stock.threshold",
            entity_type: "stock_item",
            entity_id: Some(product_id.to_string()),
            old_values: Some(json!({ "min_quantity_base": old })),
            new_values: Some(json!({ "min_quantity_base": req.min_quantity_base })),
            reason: None,
            ip_address: None,
        },
    )
    .await?;
    let v = view_tx(&mut tx, depot_id, product_id).await?;
    tx.commit().await?;
    Ok(v)
}
