//! Clients et créances : fiche client, plafond d'encours, grand livre (append-only),
//! règlements. `charge_sale` / `reverse_sale` sont appelés par les ventes dans leur transaction.
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    dto::{
        common::{
            DEFAULT_LIMIT, MAX_LIMIT, Page, like_pattern, money, optional_text, required_text,
        },
        customer::{
            CreateCustomer, CustomerListParams, CustomerPayment, LedgerParams, UpdateCustomer,
        },
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{
        accounting::PartyKind,
        customer::{Customer, LedgerEntry},
        sale::PaymentMethod,
        user::Role,
    },
    repositories::{
        audit_repo::{self, AuditEntry},
        customer_repo::{self as repo, CustomerFilter, NewCustomer, NewEntry},
        idempotency_repo::{self, Claim},
    },
    services::{accounting_close_service, cash_service},
    state::AppState,
};

/// Plafond de crédit et (dés)activation : Admin/Superuser.
const CREDIT_MANAGERS: &[Role] = &[Role::Admin, Role::Superuser];

fn not_found() -> AppError {
    AppError::NotFound("client introuvable".into())
}

/// Contrôle d'encours pur : nouveau solde ≤ plafond.
pub fn check_credit(c: &Customer, amount: Decimal) -> AppResult<Decimal> {
    let new_balance = c
        .balance
        .checked_add(amount)
        .ok_or_else(|| AppError::BadRequest("montant hors limites".into()))?;
    if new_balance > c.credit_limit {
        return Err(AppError::CreditLimitExceeded(format!(
            "encours dépassé pour {} : solde {} + crédit {} > plafond {}",
            c.name,
            c.balance.normalize(),
            amount.normalize(),
            c.credit_limit.normalize()
        )));
    }
    Ok(new_balance)
}

// ------------------------- Primitives utilisées par les ventes -------------------------

/// Verrouille un client actif rattaché à une vente (400 si inconnu ou inactif).
pub async fn lock_for_sale(conn: &mut PgConnection, id: Uuid) -> AppResult<Customer> {
    let c = repo::lock(conn, id)
        .await?
        .ok_or_else(|| AppError::BadRequest(format!("client inconnu : {id}")))?;
    if !c.is_active {
        return Err(AppError::BadRequest(format!("client inactif : {}", c.name)));
    }
    if c.phone.as_deref().is_none_or(|p| p.trim().is_empty()) {
        return Err(AppError::CustomerPhoneRequired(format!(
            "téléphone obligatoire pour le client {} : complétez sa fiche avant la vente",
            c.name
        )));
    }
    Ok(c)
}

/// Porte `amount` au débit du client (vente à crédit), dans la limite du plafond.
pub async fn charge_sale(
    conn: &mut PgConnection,
    c: &Customer,
    depot_id: Uuid,
    sale_id: Uuid,
    user_id: Uuid,
    amount: Decimal,
) -> AppResult<()> {
    check_credit(c, amount)?;
    let reference = sale_id.to_string();
    repo::post_entry(
        conn,
        NewEntry {
            customer_id: c.id,
            depot_id,
            entry_type: "sale_credit",
            amount,
            payment_method: None,
            reference_type: Some("sale"),
            reference_id: Some(&reference),
            user_id,
            note: None,
        },
    )
    .await?;
    Ok(())
}

/// Annulation d'une vente à crédit : crédite le compte (le solde peut devenir un avoir).
pub async fn reverse_sale(
    conn: &mut PgConnection,
    customer_id: Uuid,
    depot_id: Uuid,
    sale_id: Uuid,
    user_id: Uuid,
    amount: Decimal,
    reason: &str,
) -> AppResult<()> {
    let at = (depot_id, sale_id, user_id);
    credit_back(conn, customer_id, at, "sale_cancel", amount, reason).await
}

/// Retour de vente remboursé au compte : réduit la dette ou crée un avoir (lié à la vente).
pub async fn credit_sale_return(
    conn: &mut PgConnection,
    customer_id: Uuid,
    depot_id: Uuid,
    sale_id: Uuid,
    user_id: Uuid,
    amount: Decimal,
    reason: &str,
) -> AppResult<()> {
    let at = (depot_id, sale_id, user_id);
    credit_back(conn, customer_id, at, "sale_return", amount, reason).await
}

/// Écriture négative liée à une vente, sous verrou client. `at` = (dépôt, vente, utilisateur).
async fn credit_back(
    conn: &mut PgConnection,
    customer_id: Uuid,
    (depot_id, sale_id, user_id): (Uuid, Uuid, Uuid),
    entry_type: &'static str,
    amount: Decimal,
    reason: &str,
) -> AppResult<()> {
    repo::lock(conn, customer_id).await?.ok_or_else(not_found)?;
    let reference = sale_id.to_string();
    repo::post_entry(
        conn,
        NewEntry {
            customer_id,
            depot_id,
            entry_type,
            amount: -amount,
            payment_method: None,
            reference_type: Some("sale"),
            reference_id: Some(&reference),
            user_id,
            note: Some(reason),
        },
    )
    .await?;
    Ok(())
}

// ------------------------------------ Cas d'usage HTTP ------------------------------------

pub async fn list(state: &AppState, p: CustomerListParams) -> AppResult<Page<Customer>> {
    let limit = p.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let offset = p.offset.unwrap_or(0).max(0);
    let term = p.search.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let like = term.map(like_pattern);
    let items = repo::list(
        &state.db,
        CustomerFilter {
            like: like.as_deref(),
            phone: term,
            with_balance: p.with_balance,
            updated_since: p.updated_since,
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

pub async fn get(state: &AppState, id: Uuid) -> AppResult<Customer> {
    let mut conn = state.db.acquire().await?;
    repo::find(&mut conn, id).await?.ok_or_else(not_found)
}

/// `COMPTOIR` = auxiliaire comptable des ventes anonymes : réservé (casse ignorée).
fn customer_code(value: &str) -> AppResult<String> {
    let code = required_text("code", value, 50)?;
    if code.eq_ignore_ascii_case("COMPTOIR") {
        return Err(AppError::BadRequest(
            "code : « COMPTOIR » est réservé aux ventes anonymes".into(),
        ));
    }
    Ok(code)
}

/// Client de passage : fiche retrouvée par téléphone (chiffres) ou créée sans crédit.
/// Verrou par numéro, puis ordre stock → client respecté par l'appelant.
pub async fn walk_in_customer(
    conn: &mut PgConnection,
    digits: &str,
    name: Option<&str>,
) -> AppResult<Uuid> {
    repo::lock_phone(conn, digits).await?;
    if let Some((id, active)) = repo::find_by_phone(conn, digits).await? {
        if !active {
            return Err(AppError::BadRequest(
                "client inactif : réactivez sa fiche avant la vente".into(),
            ));
        }
        return Ok(id);
    }
    let code = format!("PASS-{digits}");
    let c = repo::insert(
        conn,
        NewCustomer {
            code: &code,
            name: name.unwrap_or("Client de passage"),
            phone: Some(digits),
            address: None,
            credit_limit: Decimal::ZERO,
        },
    )
    .await?;
    Ok(c.id)
}

pub async fn create(state: &AppState, auth: &AuthUser, req: CreateCustomer) -> AppResult<Customer> {
    let code = customer_code(&req.code)?;
    let name = required_text("name", &req.name, 200)?;
    let phone = optional_text("phone", req.phone.as_deref(), 30)?.ok_or_else(|| {
        AppError::CustomerPhoneRequired("téléphone obligatoire pour tout client".into())
    })?;
    let address = optional_text("address", req.address.as_deref(), 500)?;
    let credit_limit =
        money::validate_opt("credit_limit", req.credit_limit)?.unwrap_or(Decimal::ZERO);
    if !credit_limit.is_zero() {
        auth.require_role(CREDIT_MANAGERS)?;
    }

    let mut tx = state.db.begin().await?;
    let c = repo::insert(
        &mut tx,
        NewCustomer {
            code: &code,
            name: &name,
            phone: Some(phone.as_str()),
            address: address.as_deref(),
            credit_limit,
        },
    )
    .await?;
    if !credit_limit.is_zero() {
        audit_credit(&mut tx, auth, &c, None).await?;
    }
    tx.commit().await?;
    Ok(c)
}

async fn audit_credit(
    conn: &mut PgConnection,
    auth: &AuthUser,
    c: &Customer,
    old: Option<Value>,
) -> AppResult<()> {
    audit_repo::insert(
        conn,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: None,
            action: "customer.credit",
            entity_type: "customer",
            entity_id: Some(c.id.to_string()),
            old_values: old,
            new_values: Some(json!({ "credit_limit": c.credit_limit, "is_active": c.is_active })),
            reason: None,
            ip_address: None,
        },
    )
    .await?;
    Ok(())
}

/// Journal d'audit d'un changement de code de tiers (client ou fournisseur).
pub async fn audit_code(
    conn: &mut PgConnection,
    auth: &AuthUser,
    action: &'static str,
    entity_type: &'static str,
    id: Uuid,
    old_code: &str,
    new_code: &str,
) -> AppResult<()> {
    audit_repo::insert(
        conn,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: None,
            action,
            entity_type,
            entity_id: Some(id.to_string()),
            old_values: Some(json!({ "code": old_code })),
            new_values: Some(json!({ "code": new_code })),
            reason: None,
            ip_address: None,
        },
    )
    .await?;
    Ok(())
}

pub async fn update(
    state: &AppState,
    auth: &AuthUser,
    id: Uuid,
    req: UpdateCustomer,
) -> AppResult<Customer> {
    let credit_limit = money::validate_opt("credit_limit", req.credit_limit)?;
    if credit_limit.is_some() || req.is_active.is_some() {
        auth.require_role(CREDIT_MANAGERS)?;
    }

    let mut tx = state.db.begin().await?;
    let mut c = repo::lock(&mut tx, id).await?.ok_or_else(not_found)?;
    let old = json!({ "credit_limit": c.credit_limit, "is_active": c.is_active });
    // Code = auxiliaire comptable : changement réservé Admin/Superuser, audité, refusé une
    // fois le code présent dans une période clôturée.
    let mut code_change = None;
    if let Some(code) = &req.code {
        let code = customer_code(code)?;
        if code != c.code {
            auth.require_role(CREDIT_MANAGERS)?;
            accounting_close_service::ensure_party_code_editable(
                &mut tx,
                PartyKind::Customer,
                &c.code,
            )
            .await?;
            code_change = Some(std::mem::replace(&mut c.code, code));
        }
    }
    if let Some(name) = &req.name {
        c.name = required_text("name", name, 200)?;
    }
    if let Some(phone) = &req.phone {
        c.phone = Some(optional_text("phone", Some(phone), 30)?.ok_or_else(|| {
            AppError::CustomerPhoneRequired(
                "le téléphone d'un client ne peut pas être effacé".into(),
            )
        })?);
    }
    if let Some(address) = &req.address {
        c.address = optional_text("address", Some(address), 500)?;
    }
    let sensitive = credit_limit.is_some_and(|l| l != c.credit_limit)
        || req.is_active.is_some_and(|a| a != c.is_active);
    if let Some(l) = credit_limit {
        c.credit_limit = l;
    }
    if let Some(a) = req.is_active {
        c.is_active = a;
    }
    let c = repo::update(&mut tx, &c).await?;
    if sensitive {
        audit_credit(&mut tx, auth, &c, Some(old)).await?;
    }
    if let Some(old_code) = code_change {
        audit_code(
            &mut tx,
            auth,
            "customer.code",
            "customer",
            c.id,
            &old_code,
            &c.code,
        )
        .await?;
    }
    tx.commit().await?;
    Ok(c)
}

pub async fn ledger(state: &AppState, id: Uuid, p: LedgerParams) -> AppResult<Page<LedgerEntry>> {
    get(state, id).await?;
    let limit = p.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let offset = p.offset.unwrap_or(0).max(0);
    let items = repo::ledger(&state.db, id, limit, offset).await?;
    Ok(Page {
        items,
        limit,
        offset,
    })
}

/// Règlement client : réduit la créance (≤ solde dû). Espèces → caisse de l'encaisseur.
/// Idempotent (rejeu offline). Renvoie (créé, fiche client à jour).
pub async fn pay(
    state: &AppState,
    auth: &AuthUser,
    id: Uuid,
    req: CustomerPayment,
) -> AppResult<(bool, Value)> {
    auth.ensure_depot_access(state, req.depot_id).await?;
    let key = req.idempotency_key.trim();
    if !(8..=100).contains(&key.len()) {
        return Err(AppError::BadRequest(
            "idempotency_key : 8 à 100 caractères".into(),
        ));
    }
    if req.method == PaymentMethod::Credit {
        return Err(AppError::BadRequest(
            "un règlement ne peut pas être à crédit".into(),
        ));
    }
    let amount = money::validate("amount", req.amount)?;
    if amount.is_zero() {
        return Err(AppError::BadRequest("amount doit être > 0".into()));
    }
    let reference = optional_text("reference", req.reference.as_deref(), 100)?;

    let request = json!({ "customer_id": id, "body": &req });
    let mut tx = state.db.begin().await?;
    match idempotency_repo::claim(&mut tx, auth.id(), key, "customer.payment", &request).await? {
        Claim::New => {}
        Claim::Replay(Some(stored)) => return Ok((false, stored)),
        Claim::Replay(None) => {
            return Err(AppError::Conflict(
                "idempotency_key déjà utilisée pour une autre requête".into(),
            ));
        }
    }
    crate::services::stock_service::ensure_active_depot(&mut tx, req.depot_id).await?;
    let c = repo::lock(&mut tx, id).await?.ok_or_else(not_found)?;
    if amount > c.balance {
        return Err(AppError::BadRequest(format!(
            "règlement {} supérieur au solde dû {}",
            amount.normalize(),
            c.balance.normalize().max(Decimal::ZERO)
        )));
    }
    repo::post_entry(
        &mut tx,
        NewEntry {
            customer_id: id,
            depot_id: req.depot_id,
            entry_type: "payment",
            amount: -amount,
            payment_method: Some(req.method.as_str()),
            reference_type: None,
            reference_id: reference.as_deref(),
            user_id: auth.id(),
            note: None,
        },
    )
    .await?;
    if req.method == PaymentMethod::Cash {
        cash_service::record_customer_payment(&mut tx, auth.id(), req.depot_id, id, amount).await?;
    }
    let after = repo::find(&mut tx, id).await?.ok_or_else(not_found)?;
    let response = serde_json::to_value(&after)
        .map_err(|e| AppError::Internal(format!("sérialisation client : {e}")))?;
    idempotency_repo::store_response(&mut tx, auth.id(), key, &response).await?;
    tx.commit().await?;
    Ok((true, response))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn customer(balance: i64, limit: i64) -> Customer {
        Customer {
            id: Uuid::nil(),
            code: "C1".into(),
            name: "Bar".into(),
            phone: None,
            address: None,
            credit_limit: Decimal::from(limit),
            balance: Decimal::from(balance),
            is_active: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn credit_limit_is_inclusive() {
        assert_eq!(
            check_credit(&customer(400, 1000), Decimal::from(600)).ok(),
            Some(Decimal::from(1000))
        );
        assert!(matches!(
            check_credit(&customer(400, 1000), Decimal::from(601)),
            Err(AppError::CreditLimitExceeded(_))
        ));
        // Plafond 0 = pas de crédit ; un avoir (solde négatif) est consommable.
        assert!(check_credit(&customer(0, 0), Decimal::ONE).is_err());
        assert!(check_credit(&customer(-500, 0), Decimal::from(500)).is_ok());
    }
}
