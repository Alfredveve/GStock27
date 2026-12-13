//! Consignes / emballages : catalogue, composition des conditionnements en emballages consignés,
//! vides par dépôt, soldes clients (emballages à rendre) et fournisseurs (emballages dus).
//! `apply` est la primitive transactionnelle (réutilisable par ventes/achats) : verrous par
//! emballage trié (vides du dépôt puis solde du tiers), soldes jamais négatifs, journal append-only.
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::PgConnection;
use std::collections::{BTreeMap, HashMap, HashSet};
use uuid::Uuid;

use crate::{
    dto::{
        common::{DEFAULT_LIMIT, MAX_LIMIT, Page, money, optional_text, required_text},
        container::{
            BalancesResponse, ContainerListParams, ContainerMovementParams, ContainerOpLine,
            ContainerOperation, CreateContainer, OperationResponse, SetComposition,
            UpdateContainer,
        },
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{
        container::{
            CompositionItem, Container, ContainerBalance, ContainerMovement, ContainerMovementType,
            ContainerMovementView,
        },
        user::Role,
    },
    repositories::{
        audit_repo::{self, AuditEntry},
        catalog_repo,
        container_repo::{self as repo, NewMovement},
        customer_repo,
        idempotency_repo::{self, Claim},
        purchase_repo,
    },
    services::{cash_service, stock_service},
    state::AppState,
};

const MANAGERS: &[Role] = &[Role::Admin, Role::Superuser];
const MAX_LINES: usize = 200;
const MAX_QTY: i64 = 1_000_000;
const MAX_COMPOSITION_QTY: i32 = 10_000;

fn overflow() -> AppError {
    AppError::BadRequest("quantité hors limites".into())
}

fn not_found() -> AppError {
    AppError::NotFound("emballage introuvable".into())
}

// ------------------------------------ Catalogue ------------------------------------

pub async fn list(state: &AppState, p: ContainerListParams) -> AppResult<Vec<Container>> {
    Ok(repo::list(&state.db, p.include_inactive).await?)
}

pub async fn create(
    state: &AppState,
    auth: &AuthUser,
    req: CreateContainer,
) -> AppResult<Container> {
    auth.require_role(MANAGERS)?;
    let code = required_text("code", &req.code, 50)?;
    let name = required_text("name", &req.name, 200)?;
    let price = money::validate_opt("deposit_price", req.deposit_price)?.unwrap_or(Decimal::ZERO);
    let mut tx = state.db.begin().await?;
    let c = repo::insert(&mut tx, &code, &name, price).await?;
    tx.commit().await?;
    Ok(c)
}

/// Modification ; un changement de prix de consigne est audité.
pub async fn update(
    state: &AppState,
    auth: &AuthUser,
    id: Uuid,
    req: UpdateContainer,
) -> AppResult<Container> {
    auth.require_role(MANAGERS)?;
    let price = money::validate_opt("deposit_price", req.deposit_price)?;
    let mut tx = state.db.begin().await?;
    let mut c = repo::lock(&mut tx, id).await?.ok_or_else(not_found)?;
    let old_price = c.deposit_price;
    if let Some(code) = &req.code {
        c.code = required_text("code", code, 50)?;
    }
    if let Some(name) = &req.name {
        c.name = required_text("name", name, 200)?;
    }
    if let Some(p) = price {
        c.deposit_price = p;
    }
    if let Some(a) = req.is_active {
        c.is_active = a;
    }
    let c = repo::update(&mut tx, &c).await?;
    if c.deposit_price != old_price {
        audit_repo::insert(
            &mut tx,
            AuditEntry {
                user_id: Some(auth.id()),
                depot_id: None,
                action: "container.deposit_price",
                entity_type: "container",
                entity_id: Some(id.to_string()),
                old_values: Some(json!({ "deposit_price": old_price })),
                new_values: Some(json!({ "deposit_price": c.deposit_price })),
                reason: None,
                ip_address: None,
            },
        )
        .await?;
    }
    tx.commit().await?;
    Ok(c)
}

// ----------------------------------- Composition -----------------------------------

pub async fn get_composition(
    state: &AppState,
    product_id: Uuid,
    packaging_id: Uuid,
) -> AppResult<Vec<CompositionItem>> {
    let mut tx = state.db.begin().await?;
    catalog_repo::find_packaging_for_update(&mut tx, product_id, packaging_id)
        .await?
        .ok_or_else(|| AppError::NotFound("conditionnement introuvable".into()))?;
    let items = repo::composition_for(&mut tx, &[packaging_id]).await?;
    tx.commit().await?;
    Ok(items)
}

/// Remplace la composition d'un conditionnement (ex. casier 24 → 1 casier + 24 bouteilles).
pub async fn set_composition(
    state: &AppState,
    auth: &AuthUser,
    product_id: Uuid,
    packaging_id: Uuid,
    req: SetComposition,
) -> AppResult<Vec<CompositionItem>> {
    auth.require_role(MANAGERS)?;
    let mut seen = HashSet::new();
    for i in &req.items {
        if !(1..=MAX_COMPOSITION_QTY).contains(&i.quantity) {
            return Err(AppError::BadRequest(format!(
                "quantité entre 1 et {MAX_COMPOSITION_QTY}"
            )));
        }
        if !seen.insert(i.container_id) {
            return Err(AppError::BadRequest(format!(
                "emballage en double : {}",
                i.container_id
            )));
        }
    }
    let mut tx = state.db.begin().await?;
    catalog_repo::find_packaging_for_update(&mut tx, product_id, packaging_id)
        .await?
        .ok_or_else(|| AppError::NotFound("conditionnement introuvable".into()))?;
    let ids: Vec<Uuid> = req.items.iter().map(|i| i.container_id).collect();
    let found: HashMap<Uuid, Container> = repo::find_many(&mut tx, &ids)
        .await?
        .into_iter()
        .map(|c| (c.id, c))
        .collect();
    for id in &ids {
        match found.get(id) {
            None => return Err(AppError::BadRequest(format!("emballage inconnu : {id}"))),
            Some(c) if !c.is_active => {
                return Err(AppError::BadRequest(format!(
                    "emballage inactif : {}",
                    c.code
                )));
            }
            Some(_) => {}
        }
    }
    repo::clear_composition(&mut tx, packaging_id).await?;
    for i in &req.items {
        repo::add_composition(&mut tx, packaging_id, i.container_id, i.quantity).await?;
    }
    catalog_repo::touch_product(&mut tx, product_id).await?;
    let items = repo::composition_for(&mut tx, &[packaging_id]).await?;
    tx.commit().await?;
    Ok(items)
}

/// Emballages contenus dans `qty` × chaque conditionnement, agrégés par emballage (clé triée =
/// ordre de verrouillage). Renvoie aussi les conditionnements sans emballage consigné (perdus).
pub async fn expand(
    conn: &mut PgConnection,
    lines: &[(Uuid, i64)],
) -> AppResult<(BTreeMap<Uuid, i64>, Vec<Uuid>)> {
    let ids: Vec<Uuid> = lines.iter().map(|(p, _)| *p).collect();
    let mut by_pk: HashMap<Uuid, Vec<CompositionItem>> = HashMap::new();
    for item in repo::composition_for(conn, &ids).await? {
        by_pk.entry(item.packaging_id).or_default().push(item);
    }
    let mut out = BTreeMap::new();
    let mut without = Vec::new();
    for (pk, qty) in lines {
        let Some(items) = by_pk.get(pk) else {
            without.push(*pk);
            continue;
        };
        for item in items {
            let n = qty
                .checked_mul(i64::from(item.quantity))
                .ok_or_else(overflow)?;
            let e = out.entry(item.container_id).or_insert(0i64);
            *e = e.checked_add(n).ok_or_else(overflow)?;
        }
    }
    Ok((out, without))
}

// ------------------------------------ Mouvements ------------------------------------

/// Tiers concerné par une opération.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Party {
    None,
    Customer(Uuid),
    Supplier(Uuid),
}

pub struct ApplyCtx<'a> {
    pub operation_id: Uuid,
    pub depot_id: Uuid,
    pub party: Party,
    pub reference_type: Option<&'a str>,
    pub reference_id: Option<&'a str>,
    pub user_id: Uuid,
    pub reason: Option<&'a str>,
}

/// Variation d'un emballage : vides du dépôt et solde du tiers.
#[derive(Debug, Clone, Copy)]
pub struct ContainerDelta {
    pub container_id: Uuid,
    pub kind: ContainerMovementType,
    pub empty_delta: i64,
    pub party_delta: i64,
    /// Si le solde du tiers ne couvre pas une diminution, reporter le manque sur les vides du
    /// dépôt (annulation d'une vente dont les emballages ont déjà été rendus vides).
    pub spill_to_empties: bool,
}

/// Deltas d'un type d'opération standard. Quantités > 0, sauf `adjustment` (signées).
pub fn deltas_for(
    kind: ContainerMovementType,
    quantities: &BTreeMap<Uuid, i64>,
) -> AppResult<Vec<ContainerDelta>> {
    quantities
        .iter()
        .map(|(&container_id, &n)| {
            if n == 0 || (n < 0 && kind != ContainerMovementType::Adjustment) {
                return Err(AppError::BadRequest(
                    "quantité d'emballages invalide".into(),
                ));
            }
            let (empty_delta, party_delta) = kind.deltas(n);
            Ok(ContainerDelta {
                container_id,
                kind,
                empty_delta,
                party_delta,
                spill_to_empties: false,
            })
        })
        .collect()
}

fn party_ids(
    kind: ContainerMovementType,
    party: Party,
    party_delta: i64,
) -> AppResult<(Option<Uuid>, Option<Uuid>)> {
    use ContainerMovementType as T;
    match (kind, party) {
        (T::CustomerOut | T::CustomerReturn | T::SaleCancel, Party::Customer(id)) => {
            Ok((Some(id), None))
        }
        (T::SupplierIn | T::SupplierReturn, Party::Supplier(id)) => Ok((None, Some(id))),
        (T::Adjustment | T::Exchange | T::DepositRefund, Party::None) => Ok((None, None)),
        (T::SaleCancel, Party::None) if party_delta == 0 => Ok((None, None)),
        // Reprise : vides du dépôt (sans tiers) ou solde d'un tiers.
        (T::Opening, Party::None) => Ok((None, None)),
        (T::Opening, Party::Customer(id)) => Ok((Some(id), None)),
        (T::Opening, Party::Supplier(id)) => Ok((None, Some(id))),
        _ => Err(AppError::Internal(
            "tiers incohérent avec l'opération".into(),
        )),
    }
}

/// Applique des variations d'emballages : tri stable par emballage (ordre de verrouillage
/// global ; pour un même emballage, l'ordre d'insertion est conservé), soldes jamais négatifs,
/// une ligne de journal par variation non nulle.
pub async fn apply_deltas(
    conn: &mut PgConnection,
    ctx: &ApplyCtx<'_>,
    mut deltas: Vec<ContainerDelta>,
) -> AppResult<Vec<ContainerMovement>> {
    deltas.retain(|d| d.empty_delta != 0 || d.party_delta != 0);
    deltas.sort_by_key(|d| d.container_id);
    let names: HashMap<Uuid, String> = {
        let ids: Vec<Uuid> = deltas.iter().map(|d| d.container_id).collect();
        repo::find_many(conn, &ids)
            .await?
            .into_iter()
            .map(|c| (c.id, c.code))
            .collect()
    };
    let mut out = Vec::with_capacity(deltas.len());
    for d in deltas {
        let code = names.get(&d.container_id).ok_or_else(|| {
            AppError::BadRequest(format!("emballage inconnu : {}", d.container_id))
        })?;
        let (customer_id, supplier_id) = party_ids(d.kind, ctx.party, d.party_delta)?;
        let (mut empty_delta, mut party_delta) = (d.empty_delta, d.party_delta);
        // Verrous toujours dans l'ordre : vides du dépôt, puis solde du tiers.
        let spill = d.spill_to_empties && party_delta < 0;
        let empties = if empty_delta != 0 || spill {
            Some(repo::lock_empty(conn, ctx.depot_id, d.container_id).await?)
        } else {
            None
        };
        if party_delta != 0 {
            let held = match (customer_id, supplier_id) {
                (Some(c), _) => repo::lock_customer(conn, c, d.container_id).await?,
                (_, Some(s)) => repo::lock_supplier(conn, s, d.container_id).await?,
                _ => return Err(AppError::Internal("tiers manquant".into())),
            };
            let after = held.checked_add(party_delta).ok_or_else(overflow)?;
            if after < 0 && spill {
                party_delta = -held;
                empty_delta = empty_delta.checked_add(after).ok_or_else(overflow)?;
            } else if after < 0 {
                return Err(AppError::BadRequest(format!(
                    "solde d'emballages insuffisant pour {code} : {held} en compte"
                )));
            }
        }
        if let Some(empties) = empties
            && empties.checked_add(empty_delta).ok_or_else(overflow)? < 0
        {
            return Err(AppError::BadRequest(format!(
                "vides insuffisants au dépôt pour {code} : {empties} disponibles"
            )));
        }
        if empty_delta != 0 {
            repo::add_empty(conn, ctx.depot_id, d.container_id, empty_delta).await?;
        }
        if party_delta != 0 {
            match (customer_id, supplier_id) {
                (Some(c), _) => repo::add_customer(conn, c, d.container_id, party_delta).await?,
                (_, Some(s)) => repo::add_supplier(conn, s, d.container_id, party_delta).await?,
                _ => {}
            }
        }
        if empty_delta == 0 && party_delta == 0 {
            continue;
        }
        out.push(
            repo::insert_movement(
                conn,
                NewMovement {
                    operation_id: ctx.operation_id,
                    depot_id: ctx.depot_id,
                    container_id: d.container_id,
                    movement_type: d.kind.as_str(),
                    empty_delta,
                    party_delta,
                    customer_id,
                    supplier_id,
                    reference_type: ctx.reference_type,
                    reference_id: ctx.reference_id,
                    user_id: ctx.user_id,
                    reason: ctx.reason,
                },
            )
            .await?,
        );
    }
    Ok(out)
}

/// (quantités par emballage, (conditionnement, quantité) à éclater).
pub type SplitLines = (BTreeMap<Uuid, i64>, Vec<(Uuid, i64)>);

/// Lignes « emballage ou conditionnement » : contrôle de forme, séparation directe / à éclater.
/// `signed` : quantités signées non nulles admises (ajustement).
pub fn split_lines(lines: &[ContainerOpLine], signed: bool) -> AppResult<SplitLines> {
    if lines.len() > MAX_LINES {
        return Err(AppError::BadRequest(format!(
            "{MAX_LINES} lignes d'emballages maximum"
        )));
    }
    let mut direct: BTreeMap<Uuid, i64> = BTreeMap::new();
    let mut packaged = Vec::new();
    for l in lines {
        if l.quantity.abs() > MAX_QTY || !(l.quantity > 0 || (signed && l.quantity != 0)) {
            return Err(AppError::BadRequest(format!(
                "quantité d'emballages > 0 et ≤ {MAX_QTY} (signée, non nulle, pour adjustment)"
            )));
        }
        match (l.container_id, l.packaging_id) {
            (Some(c), None) => {
                let e = direct.entry(c).or_insert(0);
                *e = e.checked_add(l.quantity).ok_or_else(overflow)?;
            }
            (None, Some(p)) => packaged.push((p, l.quantity)),
            _ => {
                return Err(AppError::BadRequest(
                    "chaque ligne d'emballage : container_id ou packaging_id (exclusifs)".into(),
                ));
            }
        }
    }
    Ok((direct, packaged))
}

/// Éclate les conditionnements (400 s'ils n'ont aucun emballage consigné) et agrège.
pub async fn resolve_lines(
    conn: &mut PgConnection,
    mut direct: BTreeMap<Uuid, i64>,
    packaged: &[(Uuid, i64)],
) -> AppResult<BTreeMap<Uuid, i64>> {
    if !packaged.is_empty() {
        let (expanded, without) = expand(conn, packaged).await?;
        if let Some(missing) = without.first() {
            return Err(AppError::BadRequest(format!(
                "conditionnement sans emballage consigné : {missing}"
            )));
        }
        for (c, n) in expanded {
            let e = direct.entry(c).or_insert(0);
            *e = e.checked_add(n).ok_or_else(overflow)?;
        }
    }
    direct.retain(|_, n| *n != 0);
    Ok(direct)
}

/// Prix de consigne des emballages (inconnu → 400).
pub async fn prices(conn: &mut PgConnection, ids: &[Uuid]) -> AppResult<HashMap<Uuid, Decimal>> {
    let found: HashMap<Uuid, Decimal> = repo::find_many(conn, ids)
        .await?
        .into_iter()
        .map(|c| (c.id, c.deposit_price))
        .collect();
    if let Some(missing) = ids.iter().find(|id| !found.contains_key(id)) {
        return Err(AppError::BadRequest(format!(
            "emballage inconnu : {missing}"
        )));
    }
    Ok(found)
}

/// Opération manuelle : sortie/retour client (tout utilisateur du dépôt) ; réception/retour
/// fournisseur et ajustement (Admin/Superuser, ajustements audités). Idempotente.
pub async fn operate(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    req: ContainerOperation,
) -> AppResult<Value> {
    use ContainerMovementType as T;
    if matches!(
        req.movement_type,
        T::SupplierIn | T::SupplierReturn | T::Adjustment
    ) {
        auth.require_role(MANAGERS)?;
    }
    auth.ensure_depot_access(state, depot_id).await?;
    let key = req.idempotency_key.trim();
    if !(8..=100).contains(&key.len()) {
        return Err(AppError::BadRequest(
            "idempotency_key : 8 à 100 caractères".into(),
        ));
    }
    let party = match (req.movement_type, req.customer_id, req.supplier_id) {
        (T::CustomerOut | T::CustomerReturn, Some(c), None) => Party::Customer(c),
        (T::SupplierIn | T::SupplierReturn, None, Some(s)) => Party::Supplier(s),
        (T::Adjustment | T::DepositRefund, None, None) => Party::None,
        (T::Exchange | T::SaleCancel, _, _) => {
            return Err(AppError::BadRequest(
                "exchange et sale_cancel sont réservés aux ventes".into(),
            ));
        }
        _ => {
            return Err(AppError::BadRequest(
                "customer_id requis pour customer_*, supplier_id pour supplier_*, aucun tiers pour adjustment / deposit_refund".into(),
            ));
        }
    };
    let reason = match req.movement_type {
        T::Adjustment => Some(required_text(
            "reason",
            req.reason.as_deref().unwrap_or_default(),
            255,
        )?),
        _ => optional_text("reason", req.reason.as_deref(), 255)?,
    };
    let reference = optional_text("reference", req.reference.as_deref(), 100)?;
    if req.lines.is_empty() {
        return Err(AppError::BadRequest("au moins une ligne requise".into()));
    }
    let (direct, packaged) = split_lines(&req.lines, req.movement_type == T::Adjustment)?;

    let request = json!({ "depot_id": depot_id, "body": &req });
    let mut tx = state.db.begin().await?;
    match idempotency_repo::claim(&mut tx, auth.id(), key, "container.operation", &request).await? {
        Claim::New => {}
        Claim::Replay(Some(stored)) => return Ok(stored),
        Claim::Replay(None) => {
            return Err(AppError::Conflict(
                "idempotency_key déjà utilisée pour une autre requête".into(),
            ));
        }
    }
    stock_service::ensure_active_depot(&mut tx, depot_id).await?;
    match party {
        Party::Customer(id) => {
            customer_repo::find(&mut tx, id)
                .await?
                .ok_or_else(|| AppError::BadRequest(format!("client inconnu : {id}")))?;
        }
        Party::Supplier(id) => {
            purchase_repo::find_supplier(&mut tx, id)
                .await?
                .ok_or_else(|| AppError::BadRequest(format!("fournisseur inconnu : {id}")))?;
        }
        Party::None => {}
    }
    let direct = resolve_lines(&mut tx, direct, &packaged).await?;
    if direct.is_empty() {
        return Err(AppError::BadRequest("aucun mouvement d'emballage".into()));
    }

    let operation_id = Uuid::new_v4();
    let ctx = ApplyCtx {
        operation_id,
        depot_id,
        party,
        reference_type: reference.as_ref().map(|_| "manual"),
        reference_id: reference.as_deref(),
        user_id: auth.id(),
        reason: reason.as_deref(),
    };
    let movements = apply_deltas(&mut tx, &ctx, deltas_for(req.movement_type, &direct)?).await?;
    // Remboursement de consigne : prix courant, espèces de la caisse de l'opérateur (après les
    // emballages : ordre des verrous emballages → caisse), audité.
    let refund_amount = if req.movement_type == T::DepositRefund {
        let ids: Vec<Uuid> = direct.keys().copied().collect();
        let prices = prices(&mut tx, &ids).await?;
        let mut amount = Decimal::ZERO;
        for (id, &n) in &direct {
            let price = prices.get(id).copied().unwrap_or_default();
            amount = price
                .checked_mul(Decimal::from(n))
                .and_then(|v| amount.checked_add(v))
                .ok_or_else(|| AppError::BadRequest("montant hors limites".into()))?;
        }
        if amount > Decimal::ZERO {
            cash_service::record_deposit_refund(&mut tx, auth.id(), depot_id, operation_id, amount)
                .await?;
        }
        audit_repo::insert(
            &mut tx,
            AuditEntry {
                user_id: Some(auth.id()),
                depot_id: Some(depot_id),
                action: "container.deposit_refund",
                entity_type: "container_operation",
                entity_id: Some(operation_id.to_string()),
                old_values: None,
                new_values: Some(json!({ "quantities": direct, "amount": amount })),
                reason: reason.as_deref(),
                ip_address: None,
            },
        )
        .await?;
        Some(amount)
    } else {
        None
    };
    if req.movement_type == T::Adjustment {
        audit_repo::insert(
            &mut tx,
            AuditEntry {
                user_id: Some(auth.id()),
                depot_id: Some(depot_id),
                action: "container.adjust",
                entity_type: "container_operation",
                entity_id: Some(operation_id.to_string()),
                old_values: None,
                new_values: Some(json!({ "quantities": direct })),
                reason: reason.as_deref(),
                ip_address: None,
            },
        )
        .await?;
    }
    let response = serde_json::to_value(OperationResponse {
        operation_id,
        movements,
        refund_amount,
    })
    .map_err(|e| AppError::Internal(format!("sérialisation emballages : {e}")))?;
    idempotency_repo::store_response(&mut tx, auth.id(), key, &response).await?;
    tx.commit().await?;
    Ok(response)
}

// ------------------------------------- Lectures -------------------------------------

fn balances(items: Vec<ContainerBalance>) -> BalancesResponse {
    let total_deposit_value = items.iter().map(|b| b.deposit_value).sum();
    BalancesResponse {
        items,
        total_deposit_value,
    }
}

pub async fn depot_balances(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
) -> AppResult<BalancesResponse> {
    auth.ensure_depot_access(state, depot_id).await?;
    Ok(balances(repo::depot_balances(&state.db, depot_id).await?))
}

pub async fn customer_balances(state: &AppState, customer_id: Uuid) -> AppResult<BalancesResponse> {
    let mut conn = state.db.acquire().await?;
    customer_repo::find(&mut conn, customer_id)
        .await?
        .ok_or_else(|| AppError::NotFound("client introuvable".into()))?;
    drop(conn);
    Ok(balances(
        repo::customer_balances(&state.db, customer_id).await?,
    ))
}

pub async fn supplier_balances(state: &AppState, supplier_id: Uuid) -> AppResult<BalancesResponse> {
    let mut conn = state.db.acquire().await?;
    purchase_repo::find_supplier(&mut conn, supplier_id)
        .await?
        .ok_or_else(|| AppError::NotFound("fournisseur introuvable".into()))?;
    drop(conn);
    Ok(balances(
        repo::supplier_balances(&state.db, supplier_id).await?,
    ))
}

pub async fn movements(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    p: ContainerMovementParams,
) -> AppResult<Page<ContainerMovementView>> {
    auth.ensure_depot_access(state, depot_id).await?;
    let limit = p.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let offset = p.offset.unwrap_or(0).max(0);
    let items = repo::list_movements(&state.db, depot_id, p.container_id, limit, offset).await?;
    Ok(Page {
        items,
        limit,
        offset,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deltas_by_movement_type() {
        use ContainerMovementType::*;
        assert_eq!(CustomerOut.deltas(3), (0, 3));
        assert_eq!(CustomerReturn.deltas(3), (3, -3));
        assert_eq!(SupplierIn.deltas(3), (0, 3));
        assert_eq!(SupplierReturn.deltas(3), (-3, -3));
        assert_eq!(Adjustment.deltas(-2), (-2, 0));
        assert_eq!(DepositRefund.deltas(3), (3, 0));
    }
}
