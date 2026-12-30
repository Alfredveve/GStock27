//! Devis : prix catalogue figés à l'émission, sans effet sur le stock ni la caisse.
//! Transformation en vente aux prix garantis (tant que le devis est valide) via `sale_service`.
use chrono::{Datelike, Duration, Utc};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use std::collections::HashMap;
use uuid::Uuid;

use crate::{
    dto::{
        common::{DEFAULT_LIMIT, MAX_LIMIT, Page, money, required_text},
        quote::{
            CancelQuote, ConvertQuote, CreateQuote, QuoteListParams, QuoteResponse,
            QuoteStatusParam,
        },
        sale::{CreateSale, CreateSaleLine},
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{quote::Quote, sale::PriceType, user::Role},
    repositories::{
        audit_repo::{self, AuditEntry},
        idempotency_repo::{self, Claim},
        quote_repo::{self as repo, NewLine, NewQuote, QuoteFilter},
        sale_repo::{self, SellablePackaging},
    },
    services::{customer_service, sale_service, stock_service},
    state::AppState,
};

const MAX_LINES: usize = 200;
const MAX_LINE_QTY: i64 = 100_000;
const MAX_VALIDITY_DAYS: i64 = 366;
const MANAGERS: &[Role] = &[Role::Admin, Role::Superuser];

fn overflow() -> AppError {
    AppError::BadRequest("quantité ou montant hors limites".into())
}

fn not_found() -> AppError {
    AppError::NotFound("devis introuvable".into())
}

fn trimmed_notes(n: Option<&str>) -> Option<String> {
    n.map(str::trim)
        .filter(|n| !n.is_empty())
        .map(|n| n.chars().take(500).collect())
}

pub async fn create(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    req: CreateQuote,
) -> AppResult<(bool, Value)> {
    auth.ensure_depot_access(state, depot_id).await?;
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
    let today = Utc::now().date_naive();
    if req.valid_until < today || req.valid_until > today + Duration::days(MAX_VALIDITY_DAYS) {
        return Err(AppError::BadRequest(format!(
            "valid_until : entre aujourd'hui et {MAX_VALIDITY_DAYS} jours"
        )));
    }
    let mut discounts = Vec::with_capacity(req.lines.len());
    for l in &req.lines {
        if !(1..=MAX_LINE_QTY).contains(&l.quantity) {
            return Err(AppError::BadRequest(format!(
                "quantité entre 1 et {MAX_LINE_QTY}"
            )));
        }
        let d = money::validate_opt("discount", l.discount)?.unwrap_or(Decimal::ZERO);
        if !d.is_zero() {
            auth.require_role(MANAGERS)?;
        }
        discounts.push(d);
    }
    let notes = trimmed_notes(req.notes.as_deref());

    let request = json!({ "depot_id": depot_id, "body": &req });
    let mut tx = state.db.begin().await?;
    match idempotency_repo::claim(&mut tx, auth.id(), key, "quote.create", &request).await? {
        Claim::New => {}
        Claim::Replay(Some(stored)) => return Ok((false, stored)),
        Claim::Replay(None) => {
            return Err(AppError::Conflict(
                "idempotency_key déjà utilisée pour une autre requête".into(),
            ));
        }
    }
    stock_service::ensure_active_depot(&mut tx, depot_id).await?;
    if let Some(c) = req.customer_id {
        customer_service::lock_for_sale(&mut tx, c).await?;
    }

    let ids: Vec<Uuid> = req.lines.iter().map(|l| l.packaging_id).collect();
    let pks: HashMap<Uuid, SellablePackaging> = sale_repo::sellable_packagings(&mut tx, &ids)
        .await?
        .into_iter()
        .map(|p| (p.packaging_id, p))
        .collect();
    let mut lines = Vec::with_capacity(req.lines.len());
    let (mut subtotal, mut discount_total) = (Decimal::ZERO, Decimal::ZERO);
    for (i, (l, discount)) in req.lines.iter().zip(discounts).enumerate() {
        let pk = pks.get(&l.packaging_id).ok_or_else(|| {
            AppError::BadRequest(format!("conditionnement inconnu : {}", l.packaging_id))
        })?;
        if !pk.is_sellable || !pk.packaging_active || !pk.product_active {
            return Err(AppError::BadRequest(format!(
                "article non vendable : {}",
                pk.name
            )));
        }
        let unit_price = match req.price_type.for_line(pk.is_base) {
            PriceType::Retail => pk.price_retail,
            PriceType::Wholesale => pk.price_wholesale,
            PriceType::Mixed => None,
        }
        .ok_or_else(|| AppError::BadRequest(format!("prix non défini pour : {}", pk.name)))?;
        let total = sale_service::line_total(unit_price, l.quantity, discount)?;
        subtotal = subtotal
            .checked_add(total + discount)
            .ok_or_else(overflow)?;
        discount_total = discount_total.checked_add(discount).ok_or_else(overflow)?;
        lines.push((i, pk, l.quantity, unit_price, discount, total));
    }

    let period = Utc::now().year();
    let seq = sale_repo::next_number(&mut tx, depot_id, "quote", period).await?;
    let number = format!(
        "{}-D{period}-{seq:06}",
        sale_repo::depot_code(&mut tx, depot_id).await?
    );
    let quote_id = repo::insert(
        &mut tx,
        NewQuote {
            depot_id,
            number: &number,
            user_id: auth.id(),
            customer_id: req.customer_id,
            price_type: req.price_type.as_str(),
            valid_until: req.valid_until,
            subtotal,
            discount_total,
            total: subtotal - discount_total,
            notes: notes.as_deref(),
        },
    )
    .await?;
    for (i, pk, quantity, unit_price, discount, line_total) in lines {
        repo::insert_line(
            &mut tx,
            NewLine {
                quote_id,
                line_no: i32::try_from(i + 1).map_err(|_| overflow())?,
                product_id: pk.product_id,
                packaging_id: pk.packaging_id,
                quantity,
                unit_price,
                discount,
                line_total,
            },
        )
        .await?;
    }
    let response = serde_json::to_value(load(&mut tx, quote_id).await?)
        .map_err(|e| AppError::Internal(format!("sérialisation devis : {e}")))?;
    idempotency_repo::store_response(&mut tx, auth.id(), key, &response).await?;
    tx.commit().await?;
    Ok((true, response))
}

async fn load(conn: &mut sqlx::PgConnection, id: Uuid) -> AppResult<QuoteResponse> {
    let quote = repo::find(conn, id).await?.ok_or_else(not_found)?;
    Ok(QuoteResponse {
        lines: repo::lines(conn, id).await?,
        quote,
    })
}

pub async fn get(state: &AppState, auth: &AuthUser, id: Uuid) -> AppResult<QuoteResponse> {
    let mut conn = state.db.acquire().await?;
    let resp = load(&mut conn, id).await?;
    drop(conn);
    auth.ensure_depot_access(state, resp.quote.depot_id)
        .await
        .map_err(|_| not_found())?;
    Ok(resp)
}

pub async fn list(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    p: QuoteListParams,
) -> AppResult<Page<Quote>> {
    auth.ensure_depot_access(state, depot_id).await?;
    let limit = p.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let offset = p.offset.unwrap_or(0).max(0);
    let q =
        p.q.as_deref()
            .map(str::trim)
            .filter(|q| !q.is_empty())
            .map(|q| q.chars().take(50).collect::<String>());
    let items = repo::list(
        &state.db,
        QuoteFilter {
            depot_id,
            from: p.from,
            to: p.to,
            status: p.status.map(|s| match s {
                QuoteStatusParam::Open => "open",
                QuoteStatusParam::Converted => "converted",
                QuoteStatusParam::Cancelled => "cancelled",
                QuoteStatusParam::Expired => "expired",
            }),
            customer_id: p.customer_id,
            q,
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

/// Annulation d'un devis ouvert (auteur ou Admin/Superuser), motif obligatoire, auditée.
pub async fn cancel(
    state: &AppState,
    auth: &AuthUser,
    id: Uuid,
    req: CancelQuote,
) -> AppResult<QuoteResponse> {
    let reason = required_text("reason", &req.reason, 500)?;
    let mut tx = state.db.begin().await?;
    let locked = repo::lock(&mut tx, id).await?.ok_or_else(not_found)?;
    auth.ensure_depot_access(state, locked.depot_id)
        .await
        .map_err(|_| not_found())?;
    let before = load(&mut tx, id).await?;
    if before.quote.user_id != auth.id() {
        auth.require_role(MANAGERS)?;
    }
    if locked.status != "open" {
        return Err(AppError::Conflict(format!(
            "devis {} : annulation impossible",
            if locked.status == "converted" {
                "déjà transformé en vente"
            } else {
                "déjà annulé"
            }
        )));
    }
    repo::mark_cancelled(&mut tx, id, auth.id(), &reason).await?;
    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: Some(locked.depot_id),
            action: "quote.cancel",
            entity_type: "quote",
            entity_id: Some(id.to_string()),
            old_values: Some(json!({ "status": "open", "number": before.quote.number,
                                     "total": before.quote.total })),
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

/// Transformation en vente (tout utilisateur du dépôt) : mêmes règles que le POS (paiements,
/// crédit, caisse, emballages), prix et remises du devis. Idempotente.
pub async fn convert(
    state: &AppState,
    auth: &AuthUser,
    id: Uuid,
    req: ConvertQuote,
) -> AppResult<(bool, Value)> {
    let quote = get(state, auth, id).await?;
    let customer_id = match (quote.quote.customer_id, req.customer_id) {
        (Some(a), Some(b)) if a != b => {
            return Err(AppError::BadRequest(
                "customer_id différent du client du devis".into(),
            ));
        }
        (Some(a), _) => Some(a),
        (None, b) => b,
    };
    // Pas de vente sans client : un devis sans client exige un client à la conversion.
    if customer_id.is_none() {
        return Err(AppError::CustomerRequired);
    }
    let price_type = match quote.quote.price_type.as_str() {
        "wholesale" => PriceType::Wholesale,
        "mixed" => PriceType::Mixed,
        _ => PriceType::Retail,
    };
    let sale = CreateSale {
        idempotency_key: req.idempotency_key,
        price_type,
        customer_id,
        walk_in: None,
        loss_override_reason: req.loss_override_reason,
        lines: quote
            .lines
            .iter()
            .map(|l| CreateSaleLine {
                packaging_id: l.packaging_id,
                quantity: l.quantity,
                discount: None,
            })
            .collect(),
        payments: req.payments,
        notes: req.notes,
        containers_returned: req.containers_returned,
    };
    sale_service::create_inner(state, auth, quote.quote.depot_id, sale, Some(id), None).await
}

/// Verrouille un devis transformable et renvoie (prix unitaire, remise) par ligne, dans l'ordre.
pub(crate) async fn lock_for_sale(
    conn: &mut sqlx::PgConnection,
    id: Uuid,
    depot_id: Uuid,
    sale: &CreateSale,
) -> AppResult<Vec<(Decimal, Decimal)>> {
    let q = repo::lock(conn, id).await?.ok_or_else(not_found)?;
    if q.depot_id != depot_id {
        return Err(not_found());
    }
    match q.status.as_str() {
        "converted" => return Err(AppError::Conflict("devis déjà transformé en vente".into())),
        "cancelled" => return Err(AppError::Conflict("devis annulé".into())),
        _ => {}
    }
    if q.expired {
        return Err(AppError::Conflict(
            "devis expiré : validité dépassée, établissez un nouveau devis".into(),
        ));
    }
    if q.price_type != sale.price_type.as_str()
        || q.customer_id.is_some_and(|c| Some(c) != sale.customer_id)
    {
        return Err(AppError::Conflict("vente différente du devis".into()));
    }
    let lines = repo::lines(conn, id).await?;
    if lines.len() != sale.lines.len()
        || lines
            .iter()
            .zip(&sale.lines)
            .any(|(a, b)| a.packaging_id != b.packaging_id || a.quantity != b.quantity)
    {
        return Err(AppError::Conflict("vente différente du devis".into()));
    }
    Ok(lines.iter().map(|l| (l.unit_price, l.discount)).collect())
}
