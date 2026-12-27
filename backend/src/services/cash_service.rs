//! Caisse : sessions par caissier/dépôt et mouvements d'espèces.
//! `record_sale` / `record_refund` sont appelés par les ventes dans leur transaction.
use rust_decimal::Decimal;
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    dto::{
        cash::{
            CashMovementParams, CloseSession, ManualKind, ManualMovement, OpenSession,
            SessionListParams, SessionResponse,
        },
        common::{DEFAULT_LIMIT, MAX_LIMIT, Page, money, required_text},
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{
        cash::{CashMovement, CashMovementType, CashSession},
        treasury::MovementType,
        user::Role,
    },
    repositories::{
        audit_repo::{self, AuditEntry},
        cash_repo::{self as repo, NewCashMovement},
    },
    services::{stock_service, treasury_service},
    state::AppState,
};

const SUPERVISORS: &[Role] = &[Role::Admin, Role::Superuser];

fn audit<'a>(
    auth: &AuthUser,
    s: &CashSession,
    action: &'a str,
    new: serde_json::Value,
    reason: Option<&'a str>,
) -> AuditEntry<'a> {
    AuditEntry {
        user_id: Some(auth.id()),
        depot_id: Some(s.depot_id),
        action,
        entity_type: "cash_session",
        entity_id: Some(s.id.to_string()),
        old_values: None,
        new_values: Some(new),
        reason,
        ip_address: None,
    }
}

/// Titulaire de la session, ou Admin/Superuser ayant accès au dépôt.
async fn ensure_can_operate(state: &AppState, auth: &AuthUser, s: &CashSession) -> AppResult<()> {
    if s.user_id == auth.id() {
        return Ok(());
    }
    auth.require_role(SUPERVISORS)?;
    auth.ensure_depot_access(state, s.depot_id).await
}

async fn respond(conn: &mut PgConnection, id: Uuid) -> AppResult<SessionResponse> {
    let session = repo::find(conn, id)
        .await?
        .ok_or_else(|| AppError::NotFound("session de caisse introuvable".into()))?;
    Ok(SessionResponse {
        current_cash: repo::balance(conn, id).await?.normalize(),
        totals: repo::totals(conn, id).await?,
        session,
    })
}

// ------------------------- Primitives utilisées par les ventes -------------------------

/// Encaisse `amount` (> 0) dans la session ouverte de `user_id`. Erreur si aucune session.
async fn record_inflow(
    conn: &mut PgConnection,
    user_id: Uuid,
    depot_id: Uuid,
    kind: CashMovementType,
    reference: (&str, Uuid),
    amount: Decimal,
) -> AppResult<Uuid> {
    let s = repo::lock_open_for(conn, user_id, depot_id)
        .await?
        .ok_or(AppError::CashSessionRequired)?;
    let reference_id = reference.1.to_string();
    repo::insert_movement(
        conn,
        NewCashMovement {
            session_id: s.id,
            depot_id,
            movement_type: kind.as_str(),
            amount,
            reference_type: Some(reference.0),
            reference_id: Some(&reference_id),
            user_id,
            reason: None,
        },
    )
    .await?;
    Ok(s.id)
}

/// Encaisse les espèces nettes d'une vente dans la session du vendeur.
pub async fn record_sale(
    conn: &mut PgConnection,
    user_id: Uuid,
    depot_id: Uuid,
    sale_id: Uuid,
    amount: Decimal,
) -> AppResult<Uuid> {
    record_inflow(
        conn,
        user_id,
        depot_id,
        CashMovementType::Sale,
        ("sale", sale_id),
        amount,
    )
    .await
}

/// Encaisse un règlement client en espèces dans la session de l'encaisseur.
pub async fn record_customer_payment(
    conn: &mut PgConnection,
    user_id: Uuid,
    depot_id: Uuid,
    customer_id: Uuid,
    amount: Decimal,
) -> AppResult<Uuid> {
    record_inflow(
        conn,
        user_id,
        depot_id,
        CashMovementType::CustomerPayment,
        ("customer", customer_id),
        amount,
    )
    .await
}

/// Rembourse `amount` (> 0) depuis la session ouverte de `user_id`, sans dépasser les espèces présentes.
pub async fn record_refund(
    conn: &mut PgConnection,
    user_id: Uuid,
    depot_id: Uuid,
    sale_id: Uuid,
    amount: Decimal,
    reason: &str,
) -> AppResult<Uuid> {
    record_outflow(
        conn,
        Outflow {
            user_id,
            depot_id,
            kind: CashMovementType::Refund,
            reference: ("sale", sale_id),
            amount,
            reason: Some(reason),
        },
    )
    .await
}

/// Paie un fournisseur en espèces depuis la session ouverte de `user_id`.
pub async fn record_supplier_payment(
    conn: &mut PgConnection,
    user_id: Uuid,
    depot_id: Uuid,
    reference: (&str, Uuid),
    amount: Decimal,
) -> AppResult<Uuid> {
    record_outflow(
        conn,
        Outflow {
            user_id,
            depot_id,
            kind: CashMovementType::SupplierPayment,
            reference,
            amount,
            reason: None,
        },
    )
    .await
}

/// Verse une commission vendeur (`payout_id`) depuis la session ouverte de `user_id` ;
/// renvoie la session débitée.
pub async fn record_commission_payout(
    conn: &mut PgConnection,
    user_id: Uuid,
    depot_id: Uuid,
    payout_id: Uuid,
    amount: Decimal,
) -> AppResult<Uuid> {
    record_outflow(
        conn,
        Outflow {
            user_id,
            depot_id,
            kind: CashMovementType::CommissionPayout,
            reference: ("commission_payout", payout_id),
            amount,
            reason: None,
        },
    )
    .await
}

/// Rembourse la consigne d'emballages rapportés (opération `operation_id`) depuis la session
/// ouverte de `user_id`.
pub async fn record_deposit_refund(
    conn: &mut PgConnection,
    user_id: Uuid,
    depot_id: Uuid,
    operation_id: Uuid,
    amount: Decimal,
) -> AppResult<Uuid> {
    record_outflow(
        conn,
        Outflow {
            user_id,
            depot_id,
            kind: CashMovementType::DepositRefund,
            reference: ("container_operation", operation_id),
            amount,
            reason: None,
        },
    )
    .await
}

struct Outflow<'a> {
    user_id: Uuid,
    depot_id: Uuid,
    kind: CashMovementType,
    reference: (&'a str, Uuid),
    /// Montant positif ; enregistré en négatif.
    amount: Decimal,
    reason: Option<&'a str>,
}

/// Sortie d'espèces de la session ouverte de l'utilisateur, sans dépasser les espèces présentes.
async fn record_outflow(conn: &mut PgConnection, o: Outflow<'_>) -> AppResult<Uuid> {
    let s = repo::lock_open_for(conn, o.user_id, o.depot_id)
        .await?
        .ok_or(AppError::CashSessionRequired)?;
    if repo::balance(conn, s.id).await? < o.amount {
        return Err(AppError::BadRequest(
            "espèces insuffisantes en caisse".into(),
        ));
    }
    let reference = o.reference.1.to_string();
    repo::insert_movement(
        conn,
        NewCashMovement {
            session_id: s.id,
            depot_id: o.depot_id,
            movement_type: o.kind.as_str(),
            amount: -o.amount,
            reference_type: Some(o.reference.0),
            reference_id: Some(&reference),
            user_id: o.user_id,
            reason: o.reason,
        },
    )
    .await?;
    Ok(s.id)
}

fn safe_entry(
    kind: MovementType,
    amount: Decimal,
    session_id: Uuid,
    user_id: Uuid,
    reason: Option<&str>,
) -> treasury_service::Entry<'_> {
    treasury_service::Entry {
        kind,
        amount,
        reference: Some(("cash_session", session_id.to_string())),
        transfer_id: None,
        user_id,
        reason,
    }
}

// ------------------------------------ Cas d'usage HTTP ------------------------------------

pub async fn open(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    req: OpenSession,
) -> AppResult<SessionResponse> {
    auth.ensure_depot_access(state, depot_id).await?;
    let float = money::validate("opening_float", req.opening_float)?;

    let mut tx = state.db.begin().await?;
    stock_service::ensure_active_depot(&mut tx, depot_id).await?;
    // Index unique partiel : une seule session ouverte par utilisateur → 409 sinon.
    let id = repo::insert_session(&mut tx, depot_id, auth.id(), float)
        .await
        .map_err(|e| match AppError::from(e) {
            AppError::Database(e)
                if e.as_database_error().and_then(|d| d.code()).as_deref() == Some("23505") =>
            {
                AppError::Conflict(
                    "une session de caisse est déjà ouverte pour cet utilisateur".into(),
                )
            }
            other => other,
        })?;
    if !float.is_zero() {
        repo::insert_movement(
            &mut tx,
            NewCashMovement {
                session_id: id,
                depot_id,
                movement_type: CashMovementType::OpeningFloat.as_str(),
                amount: float,
                reference_type: None,
                reference_id: None,
                user_id: auth.id(),
                reason: None,
            },
        )
        .await?;
        // Le fond de caisse sort du coffre du dépôt.
        treasury_service::post_safe(
            &mut tx,
            depot_id,
            safe_entry(MovementType::SessionOpen, -float, id, auth.id(), None),
        )
        .await?;
    }
    let resp = respond(&mut tx, id).await?;
    tx.commit().await?;
    Ok(resp)
}

pub async fn current(state: &AppState, auth: &AuthUser) -> AppResult<SessionResponse> {
    let s = repo::open_for_user(&state.db, auth.id())
        .await?
        .ok_or_else(|| AppError::NotFound("aucune session de caisse ouverte".into()))?;
    let mut conn = state.db.acquire().await?;
    respond(&mut conn, s.id).await
}

pub async fn get(state: &AppState, auth: &AuthUser, id: Uuid) -> AppResult<SessionResponse> {
    let mut conn = state.db.acquire().await?;
    let resp = respond(&mut conn, id).await?;
    drop(conn);
    ensure_can_operate(state, auth, &resp.session)
        .await
        .map_err(|_| AppError::NotFound("session de caisse introuvable".into()))?;
    Ok(resp)
}

/// Journal paginé d'une session (plus récent d'abord), même accès que `get`.
pub async fn movements(
    state: &AppState,
    auth: &AuthUser,
    id: Uuid,
    p: CashMovementParams,
) -> AppResult<Page<CashMovement>> {
    let session = {
        let mut conn = state.db.acquire().await?;
        repo::find(&mut conn, id).await?
    }
    .ok_or_else(|| AppError::NotFound("session de caisse introuvable".into()))?;
    ensure_can_operate(state, auth, &session)
        .await
        .map_err(|_| AppError::NotFound("session de caisse introuvable".into()))?;
    let limit = p.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let offset = p.offset.unwrap_or(0).max(0);
    let items = repo::movements_page(&state.db, id, limit, offset).await?;
    Ok(Page {
        items,
        limit,
        offset,
    })
}

pub async fn list(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    p: SessionListParams,
) -> AppResult<Page<CashSession>> {
    auth.ensure_depot_access(state, depot_id).await?;
    // Staff : uniquement ses propres sessions.
    let user_filter = if SUPERVISORS.contains(&auth.role) {
        p.user_id
    } else {
        Some(auth.id())
    };
    let limit = p.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let offset = p.offset.unwrap_or(0).max(0);
    let items = repo::list(
        &state.db,
        depot_id,
        user_filter,
        p.status.as_deref(),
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

pub async fn add_movement(
    state: &AppState,
    auth: &AuthUser,
    id: Uuid,
    req: ManualMovement,
) -> AppResult<SessionResponse> {
    let amount = money::validate("amount", req.amount)?;
    if amount.is_zero() {
        return Err(AppError::BadRequest("amount doit être > 0".into()));
    }
    let reason = required_text("reason", &req.reason, 255)?;

    let mut tx = state.db.begin().await?;
    let s = repo::lock(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::NotFound("session de caisse introuvable".into()))?;
    ensure_can_operate(state, auth, &s)
        .await
        .map_err(|_| AppError::NotFound("session de caisse introuvable".into()))?;
    if s.status != "open" {
        return Err(AppError::Conflict("session de caisse clôturée".into()));
    }
    let (kind, signed, action, safe_kind) = match req.kind {
        ManualKind::CashIn => (
            CashMovementType::CashIn,
            amount,
            "cash.in",
            MovementType::CashIn,
        ),
        ManualKind::CashOut => {
            if repo::balance(&mut tx, id).await? < amount {
                return Err(AppError::BadRequest(
                    "retrait supérieur aux espèces en caisse".into(),
                ));
            }
            (
                CashMovementType::CashOut,
                -amount,
                "cash.out",
                MovementType::CashOut,
            )
        }
    };
    // Apport : sort du coffre ; retrait : y retourne.
    treasury_service::post_safe(
        &mut tx,
        s.depot_id,
        safe_entry(safe_kind, -signed, id, auth.id(), Some(&reason)),
    )
    .await?;
    repo::insert_movement(
        &mut tx,
        NewCashMovement {
            session_id: id,
            depot_id: s.depot_id,
            movement_type: kind.as_str(),
            amount: signed,
            reference_type: None,
            reference_id: None,
            user_id: auth.id(),
            reason: Some(&reason),
        },
    )
    .await?;
    audit_repo::insert(
        &mut tx,
        audit(auth, &s, action, json!({ "amount": signed }), Some(&reason)),
    )
    .await?;
    let resp = respond(&mut tx, id).await?;
    tx.commit().await?;
    Ok(resp)
}

pub async fn close(
    state: &AppState,
    auth: &AuthUser,
    id: Uuid,
    req: CloseSession,
) -> AppResult<SessionResponse> {
    let counted = money::validate("counted_cash", req.counted_cash)?;
    let note = req
        .note
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .map(|n| n.chars().take(500).collect::<String>());

    let mut tx = state.db.begin().await?;
    let s = repo::lock(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::NotFound("session de caisse introuvable".into()))?;
    ensure_can_operate(state, auth, &s)
        .await
        .map_err(|_| AppError::NotFound("session de caisse introuvable".into()))?;
    if s.status != "open" {
        return Err(AppError::Conflict("session de caisse déjà clôturée".into()));
    }
    let expected = repo::balance(&mut tx, id).await?;
    repo::close(&mut tx, id, auth.id(), expected, counted, note.as_deref()).await?;
    let difference = counted - expected;
    // Retour au coffre : le compté, plafonné à l'attendu (un excédent déclaré n'est jamais
    // crédité ; l'écart reste porté par la caisse).
    let to_safe = counted.min(expected);
    if to_safe > Decimal::ZERO {
        treasury_service::post_safe(
            &mut tx,
            s.depot_id,
            safe_entry(MovementType::SessionClose, to_safe, id, auth.id(), None),
        )
        .await?;
    }
    audit_repo::insert(
        &mut tx,
        audit(
            auth,
            &s,
            "cash.close",
            json!({ "expected_cash": expected, "counted_cash": counted, "difference": difference }),
            note.as_deref(),
        ),
    )
    .await?;
    let resp = respond(&mut tx, id).await?;
    tx.commit().await?;
    Ok(resp)
}
