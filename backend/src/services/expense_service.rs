//! Dépenses : payées depuis un compte de trésorerie (coffre du dépôt par défaut, ou compte
//! bancaire actif), numérotées `{code_dépôt}-DE{année}-{seq:06}`, annulables une fois par
//! contre-passation. Catégories gérées par l'Admin.
use chrono::{Datelike, Utc};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    dto::{
        common::{Page, money, optional_text, required_text},
        expense::{
            CancelExpense, CreateExpense, ExpenseListParams, ExpenseSummary, SaveCategory,
            SummaryParams,
        },
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{
        expense::{ExpenseCategory, ExpenseView},
        treasury::MovementType,
        user::Role,
    },
    repositories::{
        audit_repo::{self, AuditEntry},
        expense_repo as repo,
        idempotency_repo::{self, Claim},
        sale_repo, treasury_repo,
    },
    services::treasury_service::{self, Entry},
    state::AppState,
};

const MANAGERS: &[Role] = &[Role::Admin, Role::Superuser];
const DEFAULT_LIMIT: i64 = 50;
const MAX_LIMIT: i64 = 200;

fn not_found() -> AppError {
    AppError::NotFound("dépense introuvable".into())
}

fn to_value<T: serde::Serialize>(v: &T) -> AppResult<Value> {
    serde_json::to_value(v).map_err(|e| AppError::Internal(format!("sérialisation : {e}")))
}

// ------------------------------------ Catégories ------------------------------------

pub async fn categories(state: &AppState, auth: &AuthUser) -> AppResult<Vec<ExpenseCategory>> {
    auth.require_role(MANAGERS)?;
    let mut conn = state.db.acquire().await?;
    Ok(repo::categories(&mut conn).await?)
}

fn unique_name(e: sqlx::Error) -> AppError {
    match AppError::from(e) {
        AppError::Database(e)
            if e.as_database_error().and_then(|d| d.code()).as_deref() == Some("23505") =>
        {
            AppError::Conflict("catégorie déjà existante".into())
        }
        other => other,
    }
}

pub async fn create_category(
    state: &AppState,
    auth: &AuthUser,
    req: SaveCategory,
) -> AppResult<ExpenseCategory> {
    auth.require_role(&[Role::Admin])?;
    let name = required_text("name", req.name.as_deref().unwrap_or(""), 60)?;
    let mut conn = state.db.acquire().await?;
    let id = repo::insert_category(&mut conn, &name)
        .await
        .map_err(unique_name)?;
    repo::category(&mut conn, id)
        .await?
        .ok_or_else(|| AppError::Internal("catégorie perdue".into()))
}

pub async fn update_category(
    state: &AppState,
    auth: &AuthUser,
    id: Uuid,
    req: SaveCategory,
) -> AppResult<ExpenseCategory> {
    auth.require_role(&[Role::Admin])?;
    let mut conn = state.db.acquire().await?;
    let old = repo::category(&mut conn, id)
        .await?
        .ok_or_else(|| AppError::NotFound("catégorie introuvable".into()))?;
    let name = match req.name.as_deref() {
        Some(n) => required_text("name", n, 60)?,
        None => old.name,
    };
    repo::update_category(&mut conn, id, &name, req.is_active.unwrap_or(old.is_active))
        .await
        .map_err(unique_name)?;
    repo::category(&mut conn, id)
        .await?
        .ok_or_else(|| AppError::Internal("catégorie perdue".into()))
}

// ------------------------------------ Dépenses ------------------------------------

/// Admin/Superuser + accès dépôt ; idempotente ; auditée `expense.create`. Renvoie (créée, vue).
pub async fn create(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    req: CreateExpense,
) -> AppResult<(bool, Value)> {
    auth.require_role(MANAGERS)?;
    auth.ensure_depot_access(state, depot_id).await?;
    let key = req.idempotency_key.trim();
    if !(8..=100).contains(&key.len()) {
        return Err(AppError::BadRequest(
            "idempotency_key : 8 à 100 caractères".into(),
        ));
    }
    let amount = money::validate("amount", req.amount)?;
    if amount.is_zero() {
        return Err(AppError::BadRequest("amount doit être > 0".into()));
    }
    let payee = required_text("payee", &req.payee, 120)?;
    let reason = required_text("reason", &req.reason, 255)?;
    let receipt = optional_text("receipt_ref", req.receipt_ref.as_deref(), 60)?;

    let mut tx = state.db.begin().await?;
    let category = repo::category(&mut tx, req.category_id)
        .await?
        .ok_or_else(|| AppError::BadRequest("catégorie inconnue".into()))?;
    if !category.is_active {
        return Err(AppError::BadRequest("catégorie inactive".into()));
    }
    let account_id = match req.account_id {
        None => treasury_repo::safe_id(&mut tx, depot_id)
            .await?
            .ok_or_else(|| AppError::Internal("coffre absent".into()))?,
        Some(id) => {
            let acc = treasury_repo::find(&mut tx, id)
                .await?
                .ok_or_else(|| AppError::BadRequest("compte payeur inconnu".into()))?;
            if acc.kind == "safe" && acc.depot_id != Some(depot_id) {
                return Err(AppError::BadRequest(
                    "compte payeur : coffre de ce dépôt ou compte bancaire".into(),
                ));
            }
            id
        }
    };
    let request = json!({ "depot_id": depot_id, "body": &req });
    match idempotency_repo::claim(&mut tx, auth.id(), key, "expense.create", &request).await? {
        Claim::New => {}
        Claim::Replay(Some(stored)) => return Ok((false, stored)),
        Claim::Replay(None) => {
            return Err(AppError::Conflict(
                "idempotency_key déjà utilisée pour une autre requête".into(),
            ));
        }
    }
    let id = Uuid::new_v4();
    treasury_service::post(
        &mut tx,
        account_id,
        Entry {
            kind: MovementType::Expense,
            amount: -amount,
            reference: Some(("expense", id.to_string())),
            transfer_id: None,
            user_id: auth.id(),
            reason: Some(&reason),
        },
    )
    .await?;
    let period = Utc::now().year();
    let seq = sale_repo::next_number(&mut tx, depot_id, "expense", period).await?;
    let number = format!(
        "{}-DE{period}-{seq:06}",
        sale_repo::depot_code(&mut tx, depot_id).await?
    );
    repo::insert(
        &mut tx,
        repo::NewExpense {
            id,
            number: &number,
            depot_id,
            account_id,
            category_id: category.id,
            amount,
            payee: &payee,
            reason: &reason,
            receipt_ref: receipt.as_deref(),
            user_id: auth.id(),
        },
    )
    .await?;
    let view = repo::find(&mut tx, id).await?.ok_or_else(not_found)?;
    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: Some(depot_id),
            action: "expense.create",
            entity_type: "expense",
            entity_id: Some(id.to_string()),
            old_values: None,
            new_values: Some(to_value(&view)?),
            reason: Some(&reason),
            ip_address: None,
        },
    )
    .await?;
    let response = to_value(&view)?;
    idempotency_repo::store_response(&mut tx, auth.id(), key, &response).await?;
    tx.commit().await?;
    Ok((true, response))
}

async fn accessible(state: &AppState, auth: &AuthUser, v: &ExpenseView) -> AppResult<()> {
    auth.ensure_depot_access(state, v.depot_id)
        .await
        .map_err(|_| not_found())
}

pub async fn get(state: &AppState, auth: &AuthUser, id: Uuid) -> AppResult<ExpenseView> {
    auth.require_role(MANAGERS)?;
    let mut conn = state.db.acquire().await?;
    let v = repo::find(&mut conn, id).await?.ok_or_else(not_found)?;
    accessible(state, auth, &v).await?;
    Ok(v)
}

pub async fn list(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    p: ExpenseListParams,
) -> AppResult<Page<ExpenseView>> {
    auth.require_role(MANAGERS)?;
    auth.ensure_depot_access(state, depot_id).await?;
    let limit = p.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let offset = p.offset.unwrap_or(0).max(0);
    let q = p.q.as_deref().map(str::trim).filter(|q| !q.is_empty());
    let mut conn = state.db.acquire().await?;
    let items = repo::list(
        &mut conn,
        depot_id,
        p.category_id,
        q,
        p.from,
        p.to,
        p.status.map(|s| s.as_str()),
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

/// Annulation (une fois) : mouvement inverse sur le même compte, auditée `expense.cancel`.
pub async fn cancel(
    state: &AppState,
    auth: &AuthUser,
    id: Uuid,
    req: CancelExpense,
) -> AppResult<ExpenseView> {
    auth.require_role(MANAGERS)?;
    let reason = required_text("reason", &req.reason, 255)?;
    let mut tx = state.db.begin().await?;
    let (depot_id, account_id, amount, status) =
        repo::lock(&mut tx, id).await?.ok_or_else(not_found)?;
    auth.ensure_depot_access(state, depot_id)
        .await
        .map_err(|_| not_found())?;
    if status != "active" {
        return Err(AppError::Conflict("dépense déjà annulée".into()));
    }
    treasury_service::post(
        &mut tx,
        account_id,
        Entry {
            kind: MovementType::ExpenseReversal,
            amount,
            reference: Some(("expense", id.to_string())),
            transfer_id: None,
            user_id: auth.id(),
            reason: Some(&reason),
        },
    )
    .await?;
    repo::cancel(&mut tx, id, auth.id(), &reason).await?;
    let view = repo::find(&mut tx, id).await?.ok_or_else(not_found)?;
    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: Some(depot_id),
            action: "expense.cancel",
            entity_type: "expense",
            entity_id: Some(id.to_string()),
            old_values: Some(json!({ "status": "active", "amount": amount })),
            new_values: Some(json!({ "status": "cancelled" })),
            reason: Some(&reason),
            ip_address: None,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(view)
}

/// Totaux par catégorie (défaut : mois courant, fuseau métier).
pub async fn summary(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    p: SummaryParams,
) -> AppResult<ExpenseSummary> {
    auth.require_role(MANAGERS)?;
    auth.ensure_depot_access(state, depot_id).await?;
    let mut conn = state.db.acquire().await?;
    let (from, to) = match (p.from, p.to) {
        (Some(f), Some(t)) => (f, t),
        (None, None) => repo::current_month(&mut conn, &state.business_tz).await?,
        _ => {
            return Err(AppError::BadRequest("from et to vont ensemble".into()));
        }
    };
    if from >= to {
        return Err(AppError::BadRequest(
            "période invalide : from doit précéder to".into(),
        ));
    }
    let categories = repo::summary(&mut conn, depot_id, from, to).await?;
    let total = categories.iter().map(|c| c.total).sum();
    Ok(ExpenseSummary {
        from,
        to,
        total,
        categories,
    })
}
