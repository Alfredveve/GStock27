//! Stock par dépôt. `add_stock` / `remove_stock` sont les primitives transactionnelles
//! réutilisées par les ventes, réceptions, transferts : toujours appelées dans une
//! `sqlx::Transaction`, elles verrouillent (dépôt, produit) et journalisent les mouvements.
use chrono::Utc;
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::PgConnection;
use std::collections::HashMap;
use uuid::Uuid;

use crate::{
    dto::{
        common::{DEFAULT_LIMIT, MAX_LIMIT, Page, like_pattern, money, required_text},
        stock::{
            ActivityParams, AdjustmentRequest, DepotStockTotalView, DepotTotalView,
            MovementListParams, ProductTotalView, ReplenishmentPackaging, ReplenishmentParams,
            ReplenishmentReport, ReplenishmentView, SoldView, StockListParams, StockView,
            ThresholdRequest, TotalsParams,
        },
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{
        stock::{ActivityMovement, BalanceRow, Movement, MovementType, SoldRow, StockItemRow},
        user::Role,
    },
    repositories::{
        audit_repo::{self, AuditEntry},
        catalog_repo,
        idempotency_repo::{self, Claim},
        report_repo,
        stock_repo::{self as repo, NewMovement, PackagingInfo},
    },
    services::{
        notification_service, report_service,
        unpack::{self, Bal, PlanError},
    },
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

/// Entrée de `qty` conditionnements, valorisée selon `valuation`. Si un conditionnement est
/// négatif après l'entrée (ventes hors ligne sans stock), les conditionnements supérieurs
/// disponibles sont ouverts pour le ramener à ≥ 0.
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
        Valuation::CurrentAverage => repo::last_avg_cost(conn, ctx.depot_id, pk.product_id)
            .await?
            .checked_mul(Decimal::from(qb))
            .ok_or_else(overflow)?,
    };
    let new_q = q.checked_add(qb).ok_or_else(overflow)?;
    let new_v = settle_value(new_q, v.checked_add(value_delta).ok_or_else(overflow)?);
    // Valeur réellement entrée : l'écart de régularisation d'un stock négatif y est porté,
    // le journal reste égal à `stock_value`.
    let value_delta = new_v.checked_sub(v).ok_or_else(overflow)?;
    let mut movements = vec![
        ctx.record(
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
        .await?,
    ];
    repo::set_item_totals(conn, ctx.depot_id, pk.product_id, new_q, new_v).await?;

    let (bals, base_id) = load_bals(conn, ctx.depot_id, pk.product_id).await?;
    if bals.iter().any(|b| b.quantity < 0) {
        let covers = unpack::cover_negatives(&bals).map_err(plan_error)?;
        for c in covers {
            let f = bals
                .iter()
                .find(|b| b.packaging_id == c.target)
                .map(|b| b.factor)
                .ok_or_else(|| AppError::Internal("conditionnement perdu".into()))?;
            movements.extend(
                record_unpack(conn, ctx, pk.product_id, base_id, c.target, f, &c.op).await?,
            );
        }
    }
    Ok(movements)
}

/// Valeur après une entrée, cohérente avec la quantité (`stock_items_value_sign`).
///
/// Le manque d'une vente hors ligne a été sorti au dernier CUMP connu ; l'entrée qui le
/// couvre arrive à son propre coût. Valeur absorbée = ancienne valeur + entrée, ramenée à
/// 0 si le stock retombe à zéro (aucun résidu d'arrondi), plafonnée à 0 s'il reste négatif
/// (un manque ne porte jamais de valeur positive) et à 0 au plancher s'il redevient positif.
fn settle_value(new_q: i64, absorbed: Decimal) -> Decimal {
    match new_q.cmp(&0) {
        std::cmp::Ordering::Equal => Decimal::ZERO,
        std::cmp::Ordering::Less => absorbed.min(Decimal::ZERO),
        std::cmp::Ordering::Greater => absorbed.max(Decimal::ZERO),
    }
}

fn plan_error(e: PlanError) -> AppError {
    match e {
        PlanError::Insufficient {
            requested_base,
            available_base,
        } => AppError::InsufficientStock(format!(
            "stock insuffisant : {requested_base} unités demandées, {available_base} disponibles"
        )),
        PlanError::UnknownPackaging => AppError::BadRequest("conditionnement inconnu".into()),
        PlanError::Overflow => overflow(),
    }
}

/// Soldes par conditionnement (ligne verrouillée) et identifiant de l'unité de base.
async fn load_bals(
    conn: &mut PgConnection,
    depot_id: Uuid,
    product_id: Uuid,
) -> AppResult<(Vec<Bal>, Uuid)> {
    let balances = repo::balances_tx(conn, depot_id, product_id).await?;
    let base_id = balances
        .iter()
        .find(|b| b.is_base)
        .map(|b| b.packaging_id)
        .ok_or_else(|| AppError::Internal("produit sans unité de base".into()))?;
    let bals = balances
        .iter()
        .map(|b| Bal {
            packaging_id: b.packaging_id,
            factor: i64::from(b.units_per_package),
            is_base: b.is_base,
            quantity: b.quantity,
        })
        .collect();
    Ok((bals, base_id))
}

/// Journalise une ouverture : −`count` du conditionnement ouvert, + cibles, + reste en base.
async fn record_unpack(
    conn: &mut PgConnection,
    ctx: &MoveCtx<'_>,
    product_id: Uuid,
    base_id: Uuid,
    target: Uuid,
    target_factor: i64,
    op: &unpack::Unpack,
) -> AppResult<Vec<Movement>> {
    let out_base = op.count.checked_mul(op.from_factor).ok_or_else(overflow)?;
    let in_base = op
        .into_target
        .checked_mul(target_factor)
        .ok_or_else(overflow)?;
    let mut ms = Vec::with_capacity(3);
    ms.push(
        ctx.record(
            conn,
            product_id,
            Delta::unpack(op.from, -op.count, -out_base),
        )
        .await?,
    );
    ms.push(
        ctx.record(
            conn,
            product_id,
            Delta::unpack(target, op.into_target, in_base),
        )
        .await?,
    );
    if op.into_base > 0 {
        ms.push(
            ctx.record(
                conn,
                product_id,
                Delta::unpack(base_id, op.into_base, op.into_base),
            )
            .await?,
        );
    }
    Ok(ms)
}

/// Résultat d'une sortie autorisant le manque.
#[derive(Debug)]
pub struct Removal {
    pub movements: Vec<Movement>,
    /// Unités de base sorties au-delà du stock positif (vendues sans stock).
    pub shortage_base: i64,
    /// Valeur sortie : partie couverte au CUMP + manque au dernier CUMP connu.
    pub value_out: Decimal,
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
    Ok(remove_inner(conn, ctx, pk, qty, false).await?.movements)
}

/// Sortie des ventes hors ligne : comme `remove_stock`, mais le manque (après
/// déconditionnement) rend négatif le solde du conditionnement vendu ; il est valorisé au
/// dernier CUMP connu du produit.
pub async fn remove_stock_allowing_shortage(
    conn: &mut PgConnection,
    ctx: &MoveCtx<'_>,
    pk: &PackagingInfo,
    qty: i64,
) -> AppResult<Removal> {
    remove_inner(conn, ctx, pk, qty, true).await
}

async fn remove_inner(
    conn: &mut PgConnection,
    ctx: &MoveCtx<'_>,
    pk: &PackagingInfo,
    qty: i64,
    allow_shortage: bool,
) -> AppResult<Removal> {
    if qty <= 0 {
        return Err(AppError::BadRequest("quantité de sortie invalide".into()));
    }
    let (q, v) = repo::lock_item(conn, ctx.depot_id, pk.product_id).await?;
    let (bals, base_id) = load_bals(conn, ctx.depot_id, pk.product_id).await?;
    let f = factor(pk);
    let qb = qty.checked_mul(f).ok_or_else(overflow)?;

    let ops = if allow_shortage {
        unpack::plan_with_shortage(&bals, pk.packaging_id, qty)
            .map_err(plan_error)?
            .0
    } else {
        let ops = unpack::plan(&bals, pk.packaging_id, qty).map_err(plan_error)?;
        // Un solde négatif ailleurs ne doit jamais laisser une vente en ligne vendre à vide.
        if qb > q.max(0) {
            return Err(plan_error(PlanError::Insufficient {
                requested_base: qb,
                available_base: q.max(0),
            }));
        }
        ops
    };

    let mut movements = Vec::with_capacity(ops.len() * 3 + 1);
    for op in &ops {
        movements.extend(
            record_unpack(conn, ctx, pk.product_id, base_id, pk.packaging_id, f, op).await?,
        );
    }

    // Partie couverte (stock positif) au CUMP, la dernière unité emporte la valeur restante ;
    // manque au dernier CUMP connu.
    let available = q.max(0);
    let covered = qb.min(available);
    let shortage_base = qb - covered;
    let covered_value = if covered == 0 {
        Decimal::ZERO
    } else if covered >= available {
        v
    } else {
        v.checked_mul(Decimal::from(covered))
            .and_then(|x| x.checked_div(Decimal::from(q)))
            .ok_or_else(overflow)?
    };
    let shortage_value = if shortage_base > 0 {
        repo::last_avg_cost(conn, ctx.depot_id, pk.product_id)
            .await?
            .checked_mul(Decimal::from(shortage_base))
            .ok_or_else(overflow)?
    } else {
        Decimal::ZERO
    };
    let new_q = q.checked_sub(qb).ok_or_else(overflow)?;
    // La valeur restante est arrondie une seule fois (stock_value) ; la valeur sortie est
    // ensuite déduite de ce solde stocké, pour que Σ value_delta reste égal à stock_value.
    let new_v = v
        .checked_sub(
            covered_value
                .checked_add(shortage_value)
                .ok_or_else(overflow)?,
        )
        .ok_or_else(overflow)?;
    let value_out = v.checked_sub(new_v).ok_or_else(overflow)?;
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
    repo::set_item_totals(conn, ctx.depot_id, pk.product_id, new_q, new_v).await?;
    // Alerte à chaque franchissement du seuil vers le bas (pas tant que le stock y reste).
    let item = repo::item_tx(conn, ctx.depot_id, pk.product_id).await?;
    if let Some(min) = item
        .min_quantity_base
        .filter(|min| q > *min && new_q <= *min)
    {
        notification_service::low_stock_tx(conn, ctx.depot_id, &item.name, new_q, min).await?;
    }
    Ok(Removal {
        movements,
        shortage_base,
        value_out,
    })
}

fn view(item: StockItemRow, balances: Vec<BalanceRow>, sold: Vec<SoldRow>) -> StockView {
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
    // Négatif au total ou sur un conditionnement (casier vendu hors ligne sur bouteilles).
    let to_regularize = item.quantity_base < 0 || balances.iter().any(|b| b.quantity < 0);
    StockView {
        depot_id: item.depot_id,
        product_id: item.product_id,
        sku: item.sku,
        name: item.name,
        quantity_base: item.quantity_base,
        balances: balances.into_iter().map(Into::into).collect(),
        sold: sold
            .into_iter()
            .map(|s| SoldView {
                packaging_id: s.packaging_id,
                name: s.name,
                units_per_package: s.units_per_package,
                quantity: s.quantity,
            })
            .collect(),
        stock_value: item.stock_value.normalize(),
        avg_cost,
        min_quantity_base: item.min_quantity_base,
        is_low,
        to_regularize,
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
        .filter(|b| b.quantity != 0)
        .collect();
    balances.reverse(); // du plus grand au plus petit
    Ok(view(item, balances, Vec::new()))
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
    let updated_order = match p.sort.as_deref() {
        None | Some("name") => "",
        Some("updated_desc") => "desc",
        Some("updated_asc") => "asc",
        Some(_) => {
            return Err(AppError::BadRequest(
                "tri inconnu : name, updated_desc ou updated_asc".into(),
            ));
        }
    };
    let items = repo::list_items(
        &state.db,
        depot_id,
        repo::ItemFilter {
            product_id: p.product_id,
            like: like.as_deref(),
            low_only: p.low_only,
            negative_only: p.negative_only,
            updated_order,
        },
        limit,
        offset,
    )
    .await?;
    let ids: Vec<Uuid> = items.iter().map(|i| i.product_id).collect();
    let to = p.to.unwrap_or_else(Utc::now);
    let from = match p.from {
        Some(f) => f,
        None => report_repo::day_start(&state.db, &state.business_tz).await?,
    };
    report_service::check_period(from, to)?;
    let mut by_product: HashMap<Uuid, Vec<BalanceRow>> = HashMap::new();
    for b in repo::balances_for(&state.db, depot_id, &ids).await? {
        by_product.entry(b.product_id).or_default().push(b);
    }
    let mut sold_by_product: HashMap<Uuid, Vec<SoldRow>> = HashMap::new();
    for s in repo::sold_for(&state.db, depot_id, &ids, from, to).await? {
        sold_by_product.entry(s.product_id).or_default().push(s);
    }
    let items = items
        .into_iter()
        .map(|i| {
            let b = by_product.remove(&i.product_id).unwrap_or_default();
            let s = sold_by_product.remove(&i.product_id).unwrap_or_default();
            view(i, b, s)
        })
        .collect();
    Ok(Page {
        items,
        limit,
        offset,
    })
}

/// Fenêtre d'historique de la prévision de réapprovisionnement, en jours.
pub const REPLENISHMENT_WINDOW_DAYS: i64 = 90;
const DEFAULT_HORIZON_DAYS: i64 = 30;
const MAX_HORIZON_DAYS: i64 = 365;

/// Prévision de réapprovisionnement d'un dépôt (lecture, tout utilisateur ayant accès au dépôt).
pub async fn replenishment(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    p: ReplenishmentParams,
) -> AppResult<ReplenishmentReport> {
    auth.ensure_depot_access(state, depot_id).await?;
    let horizon = p.horizon_days.unwrap_or(DEFAULT_HORIZON_DAYS);
    if !(1..=MAX_HORIZON_DAYS).contains(&horizon) {
        return Err(AppError::BadRequest(
            "horizon_days doit être entre 1 et 365".into(),
        ));
    }
    let to = Utc::now();
    let from = to - chrono::Duration::days(REPLENISHMENT_WINDOW_DAYS);
    let rows = repo::replenishment_rows(&state.db, depot_id, p.product_id, from, to).await?;
    let ids: Vec<Uuid> = rows.iter().map(|r| r.product_id).collect();
    let mut by_product: HashMap<Uuid, Vec<ReplenishmentPackaging>> = HashMap::new();
    for pk in catalog_repo::packagings_for(&state.db, &ids).await? {
        if !pk.is_active {
            continue;
        }
        by_product
            .entry(pk.product_id)
            .or_default()
            .push(ReplenishmentPackaging {
                name: pk.name,
                units_per_package: i64::from(pk.units_per_package),
                is_base: pk.is_base,
            });
    }
    let window = i128::from(REPLENISHMENT_WINDOW_DAYS);
    let horizon_wide = i128::from(horizon);
    let mut items: Vec<ReplenishmentView> = rows
        .into_iter()
        .map(|r| {
            let mut packagings = by_product.remove(&r.product_id).unwrap_or_default();
            packagings.sort_by_key(|a| std::cmp::Reverse(a.units_per_package));
            ReplenishmentView {
                needs_reorder: i128::from(r.quantity_base) * window
                    < i128::from(r.sold_base) * horizon_wide,
                product_id: r.product_id,
                sku: r.sku,
                name: r.name,
                current_base: r.quantity_base,
                min_quantity_base: r.min_quantity_base,
                sold_base: r.sold_base,
                packagings,
            }
        })
        .collect();
    items.sort_by_key(|i| !i.needs_reorder);
    Ok(ReplenishmentReport {
        window_days: REPLENISHMENT_WINDOW_DAYS,
        horizon_days: horizon,
        items,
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

/// Totaux de stock par produit sur tous les dépôts accessibles (Admin : dépôts actifs, sinon
/// `user_depots` actifs), avec le détail par dépôt. Lecture seule, tout utilisateur connecté.
pub async fn totals(
    state: &AppState,
    auth: &AuthUser,
    p: TotalsParams,
) -> AppResult<Page<ProductTotalView>> {
    let limit = p.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let offset = p.offset.unwrap_or(0).max(0);
    let like = p
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| like_pattern(&s.chars().take(100).collect::<String>()));
    let all = auth.role == Role::Admin;
    let rows =
        repo::product_totals(&state.db, auth.id(), all, like.as_deref(), limit, offset).await?;
    let ids: Vec<Uuid> = rows.iter().map(|r| r.product_id).collect();
    let mut by_product: std::collections::HashMap<Uuid, Vec<DepotTotalView>> =
        std::collections::HashMap::new();
    if !ids.is_empty() {
        for d in repo::depot_totals(&state.db, auth.id(), all, &ids).await? {
            by_product
                .entry(d.product_id)
                .or_default()
                .push(DepotTotalView {
                    depot_id: d.depot_id,
                    depot_code: d.depot_code,
                    depot_name: d.depot_name,
                    quantity_base: d.quantity_base,
                    stock_value: d.stock_value,
                });
        }
    }
    let items = rows
        .into_iter()
        .map(|r| ProductTotalView {
            depots: by_product.remove(&r.product_id).unwrap_or_default(),
            product_id: r.product_id,
            sku: r.sku,
            name: r.name,
            quantity_base: r.quantity_base,
            stock_value: r.stock_value,
        })
        .collect();
    Ok(Page {
        items,
        limit,
        offset,
    })
}

/// Valeur et alertes par dépôt accessible (tous produits confondus).
pub async fn depot_summaries(
    state: &AppState,
    auth: &AuthUser,
) -> AppResult<Vec<DepotStockTotalView>> {
    let all = auth.role == Role::Admin;
    let rows = repo::depot_summaries(&state.db, auth.id(), all).await?;
    Ok(rows
        .into_iter()
        .map(|r| DepotStockTotalView {
            depot_id: r.depot_id,
            depot_code: r.depot_code,
            depot_name: r.depot_name,
            stock_value: r.stock_value,
            products_in_stock: r.products_in_stock,
            low_stock_count: r.low_stock_count,
            to_regularize: r.to_regularize,
        })
        .collect())
}

/// Activité récente de stock de tous les dépôts accessibles (Admin : tous les dépôts actifs),
/// du plus récent au plus ancien. Lecture seule, tout utilisateur connecté.
pub async fn activity(
    state: &AppState,
    auth: &AuthUser,
    p: ActivityParams,
) -> AppResult<Page<ActivityMovement>> {
    let limit = p.limit.unwrap_or(100).clamp(1, 200);
    let items =
        repo::recent_activity(&state.db, auth.id(), auth.role == Role::Admin, limit).await?;
    Ok(Page {
        items,
        limit,
        offset: 0,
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
