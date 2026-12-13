//! Trésorerie : coffre par dépôt et comptes bancaires. Registre en ajout seul ; solde stocké
//! (≥ 0) modifié uniquement par [`post`] sous verrou du compte. Ordre des verrous : … → caisse →
//! trésorerie ; transfert : comptes par id croissant.
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    dto::{
        common::{Page, money, optional_text, required_text},
        treasury::{
            CreateBankAccount, CreateTransfer, EntryKind, ManualEntry, MovementParams,
            TransferResponse, UpdateAccount,
        },
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{
        treasury::{MovementType, TreasuryAccount, TreasuryMovement},
        user::Role,
    },
    repositories::{
        audit_repo::{self, AuditEntry},
        idempotency_repo::{self, Claim},
        sale_repo, treasury_repo as repo, user_repo,
    },
    state::AppState,
};

const MANAGERS: &[Role] = &[Role::Admin, Role::Superuser];
const NAME_MAX: usize = 100;
const DEFAULT_LIMIT: i64 = 50;
const MAX_LIMIT: i64 = 200;

/// Écriture de trésorerie (montant signé : + entrée, − sortie).
pub struct Entry<'a> {
    pub kind: MovementType,
    pub amount: Decimal,
    pub reference: Option<(&'a str, String)>,
    pub transfer_id: Option<Uuid>,
    pub user_id: Uuid,
    pub reason: Option<&'a str>,
}

fn not_found() -> AppError {
    AppError::NotFound("compte de trésorerie introuvable".into())
}

/// Écrit un mouvement sur un compte verrouillé ; refuse un compte inactif et tout solde négatif
/// (`SafeInsufficient` pour un coffre). Renvoie l'id du mouvement.
pub async fn post(conn: &mut PgConnection, account_id: Uuid, e: Entry<'_>) -> AppResult<i64> {
    let (kind, depot_id, balance, active) =
        repo::lock(conn, account_id).await?.ok_or_else(not_found)?;
    if !active {
        return Err(AppError::BadRequest("compte de trésorerie inactif".into()));
    }
    let after = (balance + e.amount).normalize();
    if after.is_sign_negative() && !after.is_zero() {
        let need = (-e.amount).normalize();
        return Err(match (kind.as_str(), depot_id) {
            ("safe", Some(d)) => AppError::SafeInsufficient(format!(
                "coffre {} insuffisant : {} disponible pour {} demandés",
                sale_repo::depot_code(conn, d).await?,
                balance.normalize(),
                need
            )),
            _ => AppError::BadRequest(format!(
                "solde bancaire insuffisant : {} disponible pour {} demandés",
                balance.normalize(),
                need
            )),
        });
    }
    let reference_id = e.reference.as_ref().map(|(_, id)| id.as_str());
    Ok(repo::insert_movement(
        conn,
        repo::NewMovement {
            account_id,
            movement_type: e.kind.as_str(),
            amount: e.amount,
            balance_after: after,
            reference_type: e.reference.as_ref().map(|(t, _)| *t),
            reference_id,
            transfer_id: e.transfer_id,
            user_id: e.user_id,
            reason: e.reason,
        },
    )
    .await?)
}

/// [`post`] sur le coffre du dépôt.
pub async fn post_safe(conn: &mut PgConnection, depot_id: Uuid, e: Entry<'_>) -> AppResult<i64> {
    let id = repo::safe_id(conn, depot_id)
        .await?
        .ok_or_else(|| AppError::Internal(format!("coffre absent pour le dépôt {depot_id}")))?;
    post(conn, id, e).await
}

// ------------------------------------ Droits ------------------------------------

/// Dépôts dont les coffres sont visibles : None = tous (Admin).
async fn visible_depots(state: &AppState, auth: &AuthUser) -> AppResult<Option<Vec<Uuid>>> {
    auth.require_role(MANAGERS)?;
    if auth.role == Role::Admin {
        return Ok(None);
    }
    Ok(Some(user_repo::depot_ids(&state.db, auth.id()).await?))
}

/// Compte accessible (banque : tout manager ; coffre : accès au dépôt), sinon 404.
async fn accessible(
    state: &AppState,
    auth: &AuthUser,
    conn: &mut PgConnection,
    id: Uuid,
) -> AppResult<TreasuryAccount> {
    auth.require_role(MANAGERS)?;
    let acc = repo::find(conn, id).await?.ok_or_else(not_found)?;
    if let Some(d) = acc.depot_id {
        auth.ensure_depot_access(state, d)
            .await
            .map_err(|_| not_found())?;
    }
    Ok(acc)
}

fn key_of(key: &str) -> AppResult<&str> {
    let k = key.trim();
    if !(8..=100).contains(&k.len()) {
        return Err(AppError::BadRequest(
            "idempotency_key : 8 à 100 caractères".into(),
        ));
    }
    Ok(k)
}

async fn claim(
    conn: &mut PgConnection,
    auth: &AuthUser,
    key: &str,
    scope: &str,
    request: &Value,
) -> AppResult<Option<Value>> {
    match idempotency_repo::claim(conn, auth.id(), key, scope, request).await? {
        Claim::New => Ok(None),
        Claim::Replay(Some(stored)) => Ok(Some(stored)),
        Claim::Replay(None) => Err(AppError::Conflict(
            "idempotency_key déjà utilisée pour une autre requête".into(),
        )),
    }
}

fn to_value<T: serde::Serialize>(v: &T) -> AppResult<Value> {
    serde_json::to_value(v).map_err(|e| AppError::Internal(format!("sérialisation : {e}")))
}

// ------------------------------------ Comptes ------------------------------------

pub async fn list_accounts(state: &AppState, auth: &AuthUser) -> AppResult<Vec<TreasuryAccount>> {
    let depots = visible_depots(state, auth).await?;
    let mut conn = state.db.acquire().await?;
    Ok(repo::list_accounts(&mut conn, depots.as_deref()).await?)
}

pub async fn create_bank(
    state: &AppState,
    auth: &AuthUser,
    req: CreateBankAccount,
) -> AppResult<TreasuryAccount> {
    auth.require_role(&[Role::Admin])?;
    let name = required_text("name", &req.name, NAME_MAX)?;
    let bank_name = optional_text("bank_name", req.bank_name.as_deref(), NAME_MAX)?;
    let number = optional_text("account_number", req.account_number.as_deref(), NAME_MAX)?;
    let mut tx = state.db.begin().await?;
    let id = repo::insert_bank(&mut tx, &name, bank_name.as_deref(), number.as_deref()).await?;
    let acc = repo::find(&mut tx, id).await?.ok_or_else(not_found)?;
    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: None,
            action: "treasury.account_create",
            entity_type: "treasury_account",
            entity_id: Some(id.to_string()),
            old_values: None,
            new_values: Some(to_value(&acc)?),
            reason: None,
            ip_address: None,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(acc)
}

/// Admin : nom/banque/numéro (banques), activation (solde nul requis pour désactiver).
pub async fn update_account(
    state: &AppState,
    auth: &AuthUser,
    id: Uuid,
    req: UpdateAccount,
) -> AppResult<TreasuryAccount> {
    auth.require_role(&[Role::Admin])?;
    let mut tx = state.db.begin().await?;
    repo::lock(&mut tx, id).await?.ok_or_else(not_found)?;
    let old = repo::find(&mut tx, id).await?.ok_or_else(not_found)?;
    let name = match req.name.as_deref() {
        Some(n) => required_text("name", n, NAME_MAX)?,
        None => old.name.clone(),
    };
    let bank_name = match req.bank_name {
        Some(v) => optional_text("bank_name", v.as_deref(), NAME_MAX)?,
        None => old.bank_name.clone(),
    };
    let number = match req.account_number {
        Some(v) => optional_text("account_number", v.as_deref(), NAME_MAX)?,
        None => old.account_number.clone(),
    };
    let active = req.is_active.unwrap_or(old.is_active);
    if old.kind == "safe" && (active != old.is_active || bank_name.is_some() || number.is_some()) {
        return Err(AppError::BadRequest(
            "coffre : seul le nom est modifiable".into(),
        ));
    }
    if !active && old.is_active && !old.balance.is_zero() {
        return Err(AppError::BadRequest(
            "désactivation impossible : solde non nul".into(),
        ));
    }
    repo::update_account(
        &mut tx,
        id,
        &name,
        bank_name.as_deref(),
        number.as_deref(),
        active,
    )
    .await?;
    let acc = repo::find(&mut tx, id).await?.ok_or_else(not_found)?;
    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: old.depot_id,
            action: "treasury.account_update",
            entity_type: "treasury_account",
            entity_id: Some(id.to_string()),
            old_values: Some(to_value(&old)?),
            new_values: Some(to_value(&acc)?),
            reason: None,
            ip_address: None,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(acc)
}

pub async fn movements(
    state: &AppState,
    auth: &AuthUser,
    id: Uuid,
    p: MovementParams,
) -> AppResult<Page<TreasuryMovement>> {
    let mut conn = state.db.acquire().await?;
    accessible(state, auth, &mut conn, id).await?;
    let limit = p.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let offset = p.offset.unwrap_or(0).max(0);
    let items = repo::movements(
        &mut conn,
        id,
        p.from,
        p.to,
        p.movement_type.as_deref(),
        limit,
        offset,
    )
    .await?;
    Ok(Page {
        items,
        limit,
        offset,
    })
}

/// Admin : opération bancaire (`bank_in`/`bank_out`, montant > 0) ou ajustement signé ≠ 0,
/// motif requis, idempotent, audité. Renvoie (créé, compte).
pub async fn manual_entry(
    state: &AppState,
    auth: &AuthUser,
    id: Uuid,
    req: ManualEntry,
) -> AppResult<(bool, Value)> {
    auth.require_role(&[Role::Admin])?;
    let key = key_of(&req.idempotency_key)?;
    let reason = match req.kind {
        EntryKind::Opening => optional_text("reason", Some(&req.reason), 255)?,
        _ => Some(required_text("reason", &req.reason, 255)?),
    };
    money::validate("amount", req.amount.abs())?;
    if req.amount.is_zero() {
        return Err(AppError::BadRequest("amount doit être non nul".into()));
    }
    let mut tx = state.db.begin().await?;
    let acc = accessible(state, auth, &mut tx, id).await?;
    let (kind, amount, action) = match req.kind {
        EntryKind::Adjustment => (MovementType::Adjustment, req.amount, "treasury.adjust"),
        EntryKind::Opening if req.amount.is_sign_negative() => {
            return Err(AppError::BadRequest("amount doit être positif".into()));
        }
        EntryKind::Opening => (MovementType::Opening, req.amount, "treasury.opening"),
        EntryKind::BankIn | EntryKind::BankOut if acc.kind != "bank" => {
            return Err(AppError::BadRequest(
                "opération bancaire réservée aux comptes bancaires".into(),
            ));
        }
        _ if req.amount.is_sign_negative() => {
            return Err(AppError::BadRequest("amount doit être positif".into()));
        }
        EntryKind::BankIn => (MovementType::BankIn, req.amount, "treasury.bank_entry"),
        EntryKind::BankOut => (MovementType::BankOut, -req.amount, "treasury.bank_entry"),
    };
    let request = json!({ "account_id": id, "body": &req });
    if let Some(stored) = claim(&mut tx, auth, key, "treasury.entry", &request).await? {
        return Ok((false, stored));
    }
    if kind == MovementType::Opening {
        repo::lock(&mut tx, id).await?.ok_or_else(not_found)?;
        if repo::has_movements(&mut tx, id).await? {
            return Err(AppError::OpeningAlreadySet(
                "solde d'ouverture refusé : le compte a déjà des mouvements".into(),
            ));
        }
    }
    let movement = post(
        &mut tx,
        id,
        Entry {
            kind,
            amount,
            reference: None,
            transfer_id: None,
            user_id: auth.id(),
            reason: reason.as_deref(),
        },
    )
    .await?;
    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: acc.depot_id,
            action,
            entity_type: "treasury_account",
            entity_id: Some(id.to_string()),
            old_values: Some(json!({ "balance": acc.balance })),
            new_values: Some(
                json!({ "movement_id": movement, "type": kind.as_str(), "amount": amount }),
            ),
            reason: reason.as_deref(),
            ip_address: None,
        },
    )
    .await?;
    let response = to_value(&repo::find(&mut tx, id).await?.ok_or_else(not_found)?)?;
    idempotency_repo::store_response(&mut tx, auth.id(), key, &response).await?;
    tx.commit().await?;
    Ok((true, response))
}

/// Versement coffre ↔ banque (Admin/Superuser, accès au dépôt du coffre), idempotent, audité.
pub async fn transfer(
    state: &AppState,
    auth: &AuthUser,
    req: CreateTransfer,
) -> AppResult<(bool, Value)> {
    auth.require_role(MANAGERS)?;
    let key = key_of(&req.idempotency_key)?;
    let amount = money::validate("amount", req.amount)?;
    if amount.is_zero() {
        return Err(AppError::BadRequest("amount doit être > 0".into()));
    }
    if req.from_account_id == req.to_account_id {
        return Err(AppError::BadRequest(
            "comptes source et destination identiques".into(),
        ));
    }
    let reference = optional_text("reference", req.reference.as_deref(), 100)?;
    let notes = optional_text("notes", req.notes.as_deref(), 500)?;
    let mut tx = state.db.begin().await?;
    let from = accessible(state, auth, &mut tx, req.from_account_id).await?;
    let to = accessible(state, auth, &mut tx, req.to_account_id).await?;
    if from.kind == to.kind {
        return Err(AppError::BadRequest(
            "versement entre un coffre et un compte bancaire uniquement".into(),
        ));
    }
    let request = to_value(&req)?;
    if let Some(stored) = claim(&mut tx, auth, key, "treasury.transfer", &request).await? {
        return Ok((false, stored));
    }
    let transfer_id = Uuid::new_v4();
    let reason = reference.as_deref().or(notes.as_deref());
    // Verrous par id croissant : pas d'interblocage entre versements croisés.
    let mut legs = [
        (from.id, MovementType::TransferOut, -amount),
        (to.id, MovementType::TransferIn, amount),
    ];
    legs.sort_by_key(|(id, ..)| *id);
    for (id, _, _) in legs {
        repo::lock(&mut tx, id).await?.ok_or_else(not_found)?;
    }
    for (id, kind, signed) in legs {
        post(
            &mut tx,
            id,
            Entry {
                kind,
                amount: signed,
                reference: Some(("treasury_transfer", transfer_id.to_string())),
                transfer_id: Some(transfer_id),
                user_id: auth.id(),
                reason,
            },
        )
        .await?;
    }
    let depot_id = from.depot_id.or(to.depot_id);
    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id,
            action: "treasury.transfer",
            entity_type: "treasury_transfer",
            entity_id: Some(transfer_id.to_string()),
            old_values: None,
            new_values: Some(json!({
                "from": from.id, "to": to.id, "amount": amount,
                "reference": reference, "notes": notes,
            })),
            reason: None,
            ip_address: None,
        },
    )
    .await?;
    let response = to_value(&TransferResponse {
        transfer_id,
        from: repo::find(&mut tx, from.id).await?.ok_or_else(not_found)?,
        to: repo::find(&mut tx, to.id).await?.ok_or_else(not_found)?,
    })?;
    idempotency_repo::store_response(&mut tx, auth.id(), key, &response).await?;
    tx.commit().await?;
    Ok((true, response))
}
