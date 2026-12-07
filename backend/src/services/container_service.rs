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
            BalancesResponse, ContainerListParams, ContainerMovementParams, ContainerOperation,
            CreateContainer, OperationResponse, SetComposition, UpdateContainer,
        },
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{
        container::{
            CompositionItem, Container, ContainerBalance, ContainerMovement, ContainerMovementType,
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
    services::stock_service,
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
#[derive(Debug, Clone, Copy)]
pub enum Party {
    None,
    Customer(Uuid),
    Supplier(Uuid),
}

pub struct ApplyCtx<'a> {
    pub operation_id: Uuid,
    pub depot_id: Uuid,
    pub kind: ContainerMovementType,
    pub party: Party,
    pub reference_type: Option<&'a str>,
    pub reference_id: Option<&'a str>,
    pub user_id: Uuid,
    pub reason: Option<&'a str>,
}

/// Applique des quantités par emballage (ordre des clés = ordre de verrouillage).
/// Quantités > 0, sauf `adjustment` (signées, non nulles).
pub async fn apply(
    conn: &mut PgConnection,
    ctx: &ApplyCtx<'_>,
    quantities: &BTreeMap<Uuid, i64>,
) -> AppResult<Vec<ContainerMovement>> {
    let (customer_id, supplier_id) = match (ctx.kind, ctx.party) {
        (
            ContainerMovementType::CustomerOut | ContainerMovementType::CustomerReturn,
            Party::Customer(id),
        ) => (Some(id), None),
        (
            ContainerMovementType::SupplierIn | ContainerMovementType::SupplierReturn,
            Party::Supplier(id),
        ) => (None, Some(id)),
        (ContainerMovementType::Adjustment, Party::None) => (None, None),
        _ => {
            return Err(AppError::Internal(
                "tiers incohérent avec l'opération".into(),
            ));
        }
    };
    let names: HashMap<Uuid, String> = {
        let ids: Vec<Uuid> = quantities.keys().copied().collect();
        repo::find_many(conn, &ids)
            .await?
            .into_iter()
            .map(|c| (c.id, c.code))
            .collect()
    };
    let mut out = Vec::with_capacity(quantities.len());
    for (&container_id, &n) in quantities {
        let code = names
            .get(&container_id)
            .ok_or_else(|| AppError::BadRequest(format!("emballage inconnu : {container_id}")))?;
        if n == 0 || (n < 0 && ctx.kind != ContainerMovementType::Adjustment) {
            return Err(AppError::BadRequest(
                "quantité d'emballages invalide".into(),
            ));
        }
        let (empty_delta, party_delta) = ctx.kind.deltas(n);
        if empty_delta != 0 {
            let empties = repo::lock_empty(conn, ctx.depot_id, container_id).await?;
            if empties.checked_add(empty_delta).ok_or_else(overflow)? < 0 {
                return Err(AppError::BadRequest(format!(
                    "vides insuffisants au dépôt pour {code} : {empties} disponibles"
                )));
            }
            repo::add_empty(conn, ctx.depot_id, container_id, empty_delta).await?;
        }
        if party_delta != 0 {
            let held = match (customer_id, supplier_id) {
                (Some(c), _) => repo::lock_customer(conn, c, container_id).await?,
                (_, Some(s)) => repo::lock_supplier(conn, s, container_id).await?,
                _ => return Err(AppError::Internal("tiers manquant".into())),
            };
            if held.checked_add(party_delta).ok_or_else(overflow)? < 0 {
                return Err(AppError::BadRequest(format!(
                    "solde d'emballages insuffisant pour {code} : {held} en compte"
                )));
            }
            match (customer_id, supplier_id) {
                (Some(c), _) => repo::add_customer(conn, c, container_id, party_delta).await?,
                (_, Some(s)) => repo::add_supplier(conn, s, container_id, party_delta).await?,
                _ => {}
            }
        }
        out.push(
            repo::insert_movement(
                conn,
                NewMovement {
                    operation_id: ctx.operation_id,
                    depot_id: ctx.depot_id,
                    container_id,
                    movement_type: ctx.kind.as_str(),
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
        (T::Adjustment, None, None) => Party::None,
        _ => {
            return Err(AppError::BadRequest(
                "customer_id requis pour customer_*, supplier_id pour supplier_*, aucun tiers pour adjustment".into(),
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
    if req.lines.is_empty() || req.lines.len() > MAX_LINES {
        return Err(AppError::BadRequest(format!(
            "1 à {MAX_LINES} lignes requises"
        )));
    }
    let mut direct: BTreeMap<Uuid, i64> = BTreeMap::new();
    let mut packaged: Vec<(Uuid, i64)> = Vec::new();
    for l in &req.lines {
        let signed_ok = req.movement_type == T::Adjustment && l.quantity != 0;
        if l.quantity.abs() > MAX_QTY || !(l.quantity > 0 || signed_ok) {
            return Err(AppError::BadRequest(format!(
                "quantité > 0 et ≤ {MAX_QTY} (signée, non nulle, pour adjustment)"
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
                    "chaque ligne : container_id ou packaging_id (exclusifs)".into(),
                ));
            }
        }
    }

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
    if !packaged.is_empty() {
        let (expanded, without) = expand(&mut tx, &packaged).await?;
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
    if direct.is_empty() {
        return Err(AppError::BadRequest("aucun mouvement d'emballage".into()));
    }

    let operation_id = Uuid::new_v4();
    let ctx = ApplyCtx {
        operation_id,
        depot_id,
        kind: req.movement_type,
        party,
        reference_type: reference.as_ref().map(|_| "manual"),
        reference_id: reference.as_deref(),
        user_id: auth.id(),
        reason: reason.as_deref(),
    };
    let movements = apply(&mut tx, &ctx, &direct).await?;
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
) -> AppResult<Page<ContainerMovement>> {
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
    }
}
