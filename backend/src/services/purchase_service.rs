//! Fournisseurs et achats réceptionnés : entrée en stock au coût réel (CUMP), dette fournisseur
//! (grand livre append-only), paiements à l'achat ou ultérieurs (espèces → caisse).
//! Ordre des verrous : stock → fournisseur → caisse.
use chrono::{Datelike, Utc};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    dto::{
        common::{
            DEFAULT_LIMIT, MAX_LIMIT, Page, like_pattern, money, optional_text, required_text,
        },
        customer::LedgerParams,
        purchase::{
            CreatePurchase, CreateSupplier, PaymentIn, PurchaseListParams, PurchaseResponse,
            SupplierListParams, SupplierPayment, UpdateSupplier,
        },
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{
        accounting::PartyKind,
        container::ContainerMovementType,
        purchase::{PurchaseSummary, Supplier, SupplierLedgerEntry},
        sale::PaymentMethod,
        stock::MovementType,
        user::Role,
    },
    repositories::{
        audit_repo::{self, AuditEntry},
        catalog_repo, container_repo,
        idempotency_repo::{self, Claim},
        purchase_repo::{
            self as repo, NewEntry, NewLine, NewPurchase, PurchaseFilter, SupplierFilter,
        },
        sale_repo, settings_repo, stock_repo,
    },
    services::{
        accounting_close_service, cash_service,
        container_service::{self, ApplyCtx, Party},
        customer_service, margin,
        purchase_order_service::{self, OrderReceipt},
        stock_service::{self, MoveCtx, Valuation},
    },
    state::AppState,
};

/// Achats, règlements et fiche fournisseur : Admin/Superuser.
const PURCHASERS: &[Role] = &[Role::Admin, Role::Superuser];
const MAX_LINES: usize = 200;
const MAX_LINE_QTY: i64 = 1_000_000;
const MAX_PAYMENTS: usize = 10;

fn overflow() -> AppError {
    AppError::BadRequest("quantité ou montant hors limites".into())
}

fn supplier_not_found() -> AppError {
    AppError::NotFound("fournisseur introuvable".into())
}

fn purchase_not_found() -> AppError {
    AppError::NotFound("achat introuvable".into())
}

fn check_key(key: &str) -> AppResult<&str> {
    let key = key.trim();
    if (8..=100).contains(&key.len()) {
        Ok(key)
    } else {
        Err(AppError::BadRequest(
            "idempotency_key : 8 à 100 caractères".into(),
        ))
    }
}

fn conflict_key() -> AppError {
    AppError::Conflict("idempotency_key déjà utilisée pour une autre requête".into())
}

/// Montant de ligne = coût unitaire × quantité (exact).
pub fn line_total(unit_cost: Decimal, quantity: i64) -> AppResult<Decimal> {
    unit_cost
        .checked_mul(Decimal::from(quantity))
        .ok_or_else(overflow)
}

/// Paiements fournisseur : jamais `credit`, montants > 0, Σ ≤ `total` (pas de trop-perçu).
/// Renvoie (paiements validés, total payé).
pub fn validate_payments(
    payments: &[PaymentIn],
    total: Decimal,
) -> AppResult<(Vec<(PaymentMethod, Decimal)>, Decimal)> {
    if payments.len() > MAX_PAYMENTS {
        return Err(AppError::BadRequest(format!(
            "{MAX_PAYMENTS} paiements maximum"
        )));
    }
    let mut out = Vec::with_capacity(payments.len());
    let mut paid = Decimal::ZERO;
    for p in payments {
        if p.method == PaymentMethod::Credit {
            return Err(AppError::BadRequest(
                "paiement fournisseur : « credit » interdit (le reste dû est automatiquement porté en dette)".into(),
            ));
        }
        let a = money::validate("payments.amount", p.amount)?;
        if a.is_zero() {
            return Err(AppError::BadRequest("payments.amount doit être > 0".into()));
        }
        paid = paid.checked_add(a).ok_or_else(overflow)?;
        out.push((p.method, a));
    }
    if paid > total {
        return Err(AppError::BadRequest(format!(
            "paiements {} supérieurs au total de l'achat {}",
            paid.normalize(),
            total.normalize()
        )));
    }
    Ok((out, paid))
}

// ------------------------------------ Fournisseurs ------------------------------------

pub async fn list_suppliers(state: &AppState, p: SupplierListParams) -> AppResult<Page<Supplier>> {
    let limit = p.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let offset = p.offset.unwrap_or(0).max(0);
    let like = p
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(like_pattern);
    let items = repo::list_suppliers(
        &state.db,
        SupplierFilter {
            like: like.as_deref(),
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

pub async fn get_supplier(state: &AppState, id: Uuid) -> AppResult<Supplier> {
    let mut conn = state.db.acquire().await?;
    repo::find_supplier(&mut conn, id)
        .await?
        .ok_or_else(supplier_not_found)
}

pub async fn create_supplier(
    state: &AppState,
    auth: &AuthUser,
    req: CreateSupplier,
) -> AppResult<Supplier> {
    auth.require_role(PURCHASERS)?;
    let code = required_text("code", &req.code, 50)?;
    let name = required_text("name", &req.name, 200)?;
    let phone = optional_text("phone", req.phone.as_deref(), 30)?;
    let address = optional_text("address", req.address.as_deref(), 500)?;
    let mut tx = state.db.begin().await?;
    let s =
        repo::insert_supplier(&mut tx, &code, &name, phone.as_deref(), address.as_deref()).await?;
    tx.commit().await?;
    Ok(s)
}

pub async fn update_supplier(
    state: &AppState,
    auth: &AuthUser,
    id: Uuid,
    req: UpdateSupplier,
) -> AppResult<Supplier> {
    auth.require_role(PURCHASERS)?;
    let mut tx = state.db.begin().await?;
    let mut s = repo::lock_supplier(&mut tx, id)
        .await?
        .ok_or_else(supplier_not_found)?;
    // Code = auxiliaire comptable : audité, refusé une fois présent dans une période close.
    let mut code_change = None;
    if let Some(code) = &req.code {
        let code = required_text("code", code, 50)?;
        if code != s.code {
            accounting_close_service::ensure_party_code_editable(
                &mut tx,
                PartyKind::Supplier,
                &s.code,
            )
            .await?;
            code_change = Some(std::mem::replace(&mut s.code, code));
        }
    }
    if let Some(name) = &req.name {
        s.name = required_text("name", name, 200)?;
    }
    if let Some(phone) = &req.phone {
        s.phone = optional_text("phone", Some(phone), 30)?;
    }
    if let Some(address) = &req.address {
        s.address = optional_text("address", Some(address), 500)?;
    }
    if let Some(a) = req.is_active {
        s.is_active = a;
    }
    let s = repo::update_supplier(&mut tx, &s).await?;
    if let Some(old_code) = code_change {
        customer_service::audit_code(
            &mut tx,
            auth,
            "supplier.code",
            "supplier",
            s.id,
            &old_code,
            &s.code,
        )
        .await?;
    }
    tx.commit().await?;
    Ok(s)
}

pub async fn ledger(
    state: &AppState,
    id: Uuid,
    p: LedgerParams,
) -> AppResult<Page<SupplierLedgerEntry>> {
    get_supplier(state, id).await?;
    let limit = p.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let offset = p.offset.unwrap_or(0).max(0);
    let items = repo::ledger(&state.db, id, limit, offset).await?;
    Ok(Page {
        items,
        limit,
        offset,
    })
}

/// Règlement fournisseur ultérieur (≤ solde dû). Espèces → sortie de la caisse du payeur.
/// Idempotent et audité. Renvoie (créé, fiche fournisseur à jour).
pub async fn pay(
    state: &AppState,
    auth: &AuthUser,
    id: Uuid,
    req: SupplierPayment,
) -> AppResult<(bool, Value)> {
    auth.require_role(PURCHASERS)?;
    auth.ensure_depot_access(state, req.depot_id).await?;
    let key = check_key(&req.idempotency_key)?;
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

    let request = json!({ "supplier_id": id, "body": &req });
    let mut tx = state.db.begin().await?;
    match idempotency_repo::claim(&mut tx, auth.id(), key, "supplier.payment", &request).await? {
        Claim::New => {}
        Claim::Replay(Some(stored)) => return Ok((false, stored)),
        Claim::Replay(None) => return Err(conflict_key()),
    }
    stock_service::ensure_active_depot(&mut tx, req.depot_id).await?;
    let s = repo::lock_supplier(&mut tx, id)
        .await?
        .ok_or_else(supplier_not_found)?;
    if amount > s.balance {
        return Err(AppError::BadRequest(format!(
            "règlement {} supérieur au solde dû {}",
            amount.normalize(),
            s.balance.normalize().max(Decimal::ZERO)
        )));
    }
    repo::post_entry(
        &mut tx,
        NewEntry {
            supplier_id: id,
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
        cash_service::record_supplier_payment(
            &mut tx,
            auth.id(),
            req.depot_id,
            ("supplier", id),
            amount,
        )
        .await?;
    }
    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: Some(req.depot_id),
            action: "supplier.payment",
            entity_type: "supplier",
            entity_id: Some(id.to_string()),
            old_values: Some(json!({ "balance": s.balance })),
            new_values: Some(json!({
                "amount": amount, "method": req.method.as_str(), "reference": reference,
            })),
            reason: None,
            ip_address: None,
        },
    )
    .await?;
    let after = repo::find_supplier(&mut tx, id)
        .await?
        .ok_or_else(supplier_not_found)?;
    let response = serde_json::to_value(&after)
        .map_err(|e| AppError::Internal(format!("sérialisation fournisseur : {e}")))?;
    idempotency_repo::store_response(&mut tx, auth.id(), key, &response).await?;
    tx.commit().await?;
    Ok((true, response))
}

// ---------------------------------------- Achats ----------------------------------------

/// Achat réceptionné : une transaction (idempotence → numéro → entrées de stock au coût saisi
/// → dette fournisseur → paiements). Le reste à payer devient une dette fournisseur.
pub async fn create(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    req: CreatePurchase,
) -> AppResult<(bool, Value)> {
    create_inner(state, auth, depot_id, req, None).await
}

/// Achat direct (`receipt` absent) ou réception d'une commande fournisseur : la commande est
/// verrouillée avant le stock et son reçu incrémenté dans la même transaction.
pub(crate) async fn create_inner(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    req: CreatePurchase,
    receipt: Option<&OrderReceipt>,
) -> AppResult<(bool, Value)> {
    auth.require_role(PURCHASERS)?;
    auth.ensure_depot_access(state, depot_id).await?;
    let key = check_key(&req.idempotency_key)?;
    if req.lines.is_empty() || req.lines.len() > MAX_LINES {
        return Err(AppError::BadRequest(format!(
            "1 à {MAX_LINES} lignes requises"
        )));
    }
    let mut costs = Vec::with_capacity(req.lines.len());
    let mut total = Decimal::ZERO;
    for l in &req.lines {
        if !(1..=MAX_LINE_QTY).contains(&l.quantity) {
            return Err(AppError::BadRequest(format!(
                "quantité entre 1 et {MAX_LINE_QTY}"
            )));
        }
        let cost = money::validate("unit_cost", l.unit_cost)?;
        let lt = line_total(cost, l.quantity)?;
        total = total.checked_add(lt).ok_or_else(overflow)?;
        costs.push((cost, lt));
    }
    let (payments, paid_total) = validate_payments(&req.payments, total)?;
    let supplier_reference =
        optional_text("supplier_reference", req.supplier_reference.as_deref(), 100)?;
    let notes = optional_text("notes", req.notes.as_deref(), 500)?;
    let (ret_direct, ret_packaged) =
        container_service::split_lines(&req.containers_returned, false)?;

    let request = match receipt {
        None => json!({ "depot_id": depot_id, "body": &req }),
        Some(r) => json!({ "depot_id": depot_id, "purchase_order_id": r.order_id, "body": &req }),
    };
    let mut tx = state.db.begin().await?;
    match idempotency_repo::claim(&mut tx, auth.id(), key, "purchase.create", &request).await? {
        Claim::New => {}
        Claim::Replay(Some(stored)) => return Ok((false, stored)),
        Claim::Replay(None) => return Err(conflict_key()),
    }
    // Verrou commande avant le stock (ordre : commande → stock → fournisseur → caisse).
    if let Some(r) = receipt {
        purchase_order_service::lock_for_receipt(&mut tx, r, depot_id, req.supplier_id, &req.lines)
            .await?;
    }
    stock_service::ensure_active_depot(&mut tx, depot_id).await?;
    let ids: Vec<Uuid> = req.lines.iter().map(|l| l.packaging_id).collect();
    let infos = stock_service::stockable_packagings(&mut tx, &ids).await?;
    // Contrôle fournisseur sans verrou : le verrou est pris après le stock (ordre global).
    let supplier = repo::find_supplier(&mut tx, req.supplier_id)
        .await?
        .ok_or_else(|| {
            AppError::BadRequest(format!("fournisseur inconnu : {}", req.supplier_id))
        })?;
    if !supplier.is_active {
        return Err(AppError::BadRequest(format!(
            "fournisseur inactif : {}",
            supplier.name
        )));
    }

    let period = Utc::now().year();
    let seq = sale_repo::next_number(&mut tx, depot_id, "purchase", period).await?;
    let number = format!(
        "{}-A{period}-{seq:06}",
        sale_repo::depot_code(&mut tx, depot_id).await?
    );
    let operation_id = Uuid::new_v4();
    let purchase_id = repo::insert_purchase(
        &mut tx,
        NewPurchase {
            depot_id,
            number: &number,
            supplier_id: supplier.id,
            supplier_reference: supplier_reference.as_deref(),
            total,
            paid_total,
            user_id: auth.id(),
            stock_operation_id: operation_id,
            notes: notes.as_deref(),
            purchase_order_id: receipt.map(|r| r.order_id),
        },
    )
    .await?;

    // Entrées de stock par produit (ordre déterministe → pas d'interblocage).
    let purchase_ref = purchase_id.to_string();
    let ctx = MoveCtx {
        operation_id,
        depot_id,
        user_id: Some(auth.id()),
        movement_type: MovementType::Receipt,
        reference_type: Some("purchase"),
        reference_id: Some(&purchase_ref),
        reason: None,
    };
    let mut order = Vec::with_capacity(req.lines.len());
    for (i, (l, (cost, lt))) in req.lines.iter().zip(costs).enumerate() {
        let pk = infos
            .get(&l.packaging_id)
            .ok_or_else(|| AppError::Internal("conditionnement perdu".into()))?;
        let line_no = i32::try_from(i + 1).map_err(|_| overflow())?;
        let order_line = receipt.and_then(|r| r.line_ids.get(i).copied());
        order.push((pk, line_no, l.quantity, cost, lt, order_line));
    }
    order.sort_by_key(|(pk, line_no, ..)| (pk.product_id, *line_no));
    for (pk, line_no, quantity, unit_cost, lt, purchase_order_line_id) in order {
        stock_service::add_stock(
            &mut tx,
            &ctx,
            pk,
            quantity,
            Valuation::PerPackage(unit_cost),
        )
        .await?;
        repo::insert_line(
            &mut tx,
            NewLine {
                purchase_id,
                line_no,
                product_id: pk.product_id,
                packaging_id: pk.packaging_id,
                quantity,
                quantity_base: quantity
                    .checked_mul(i64::from(pk.units_per_package))
                    .ok_or_else(overflow)?,
                unit_cost,
                line_total: lt,
                purchase_order_line_id,
            },
        )
        .await?;
    }
    if let Some(r) = receipt {
        purchase_order_service::record_receipt(&mut tx, r, &req.lines).await?;
    }
    // Alerte de marge (avertissement seulement) : CUMP après achat sous le seuil du produit.
    let global_margin = settings_repo::margin(&mut tx).await?;
    let product_ids: Vec<Uuid> = infos
        .values()
        .map(|pk| pk.product_id)
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    let mut margin_warnings = Vec::new();
    for product_id in product_ids {
        let stock = stock_repo::item_tx(&mut tx, depot_id, product_id).await?;
        let product = catalog_repo::find_product(&mut tx, product_id)
            .await?
            .ok_or_else(|| AppError::Internal("produit perdu".into()))?;
        let prices = catalog_repo::applicable_prices(&mut tx, product_id).await?;
        let threshold = margin::effective_threshold(product.margin_threshold, global_margin);
        let below = prices.iter().any(|(units, price)| {
            margin::packaging_below_threshold(
                *price,
                i64::from(*units),
                stock.quantity_base,
                stock.stock_value,
                threshold,
            )
        });
        if below {
            margin_warnings.push(json!({
                "product_id": product_id,
                "name": product.name,
                "threshold_percent": threshold,
            }));
        }
    }

    // Grand livre fournisseur : + total de l'achat, − chaque paiement (verrou fournisseur).
    repo::lock_supplier(&mut tx, supplier.id)
        .await?
        .ok_or_else(supplier_not_found)?;
    let entry = |entry_type, amount, method: Option<&'static str>, note| NewEntry {
        supplier_id: supplier.id,
        depot_id,
        entry_type,
        amount,
        payment_method: method,
        reference_type: Some("purchase"),
        reference_id: Some(&purchase_ref),
        user_id: auth.id(),
        note,
    };
    if !total.is_zero() {
        repo::post_entry(&mut tx, entry("purchase", total, None, None)).await?;
    }
    let mut cash = Decimal::ZERO;
    for (p, (method, amount)) in req.payments.iter().zip(&payments) {
        let reference = p
            .reference
            .as_deref()
            .map(str::trim)
            .filter(|r| !r.is_empty());
        repo::post_entry(
            &mut tx,
            entry("payment", -*amount, Some(method.as_str()), reference),
        )
        .await?;
        if *method == PaymentMethod::Cash {
            cash = cash.checked_add(*amount).ok_or_else(overflow)?;
        }
    }
    // Emballages : reçus pleins (dus au fournisseur), puis vides repris à la livraison.
    // Ordre des verrous : stock → fournisseur → emballages → caisse.
    let received: Vec<(Uuid, i64)> = req
        .lines
        .iter()
        .map(|l| (l.packaging_id, l.quantity))
        .collect();
    let (received, _) = container_service::expand(&mut tx, &received).await?;
    let returned = container_service::resolve_lines(&mut tx, ret_direct, &ret_packaged).await?;
    let mut deltas = container_service::deltas_for(ContainerMovementType::SupplierIn, &received)?;
    deltas.extend(container_service::deltas_for(
        ContainerMovementType::SupplierReturn,
        &returned,
    )?);
    container_service::apply_deltas(
        &mut tx,
        &ApplyCtx {
            operation_id,
            depot_id,
            party: Party::Supplier(supplier.id),
            reference_type: Some("purchase"),
            reference_id: Some(&purchase_ref),
            user_id: auth.id(),
            reason: None,
        },
        deltas,
    )
    .await?;
    if cash > Decimal::ZERO {
        cash_service::record_supplier_payment(
            &mut tx,
            auth.id(),
            depot_id,
            ("purchase", purchase_id),
            cash,
        )
        .await?;
    }

    let resp = load(&mut tx, purchase_id).await?;
    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: Some(depot_id),
            action: "purchase.create",
            entity_type: "purchase",
            entity_id: Some(purchase_ref.clone()),
            old_values: None,
            new_values: Some(json!({
                "number": number, "supplier_id": supplier.id, "total": total,
                "paid_total": paid_total, "stock_operation_id": operation_id,
            })),
            reason: None,
            ip_address: None,
        },
    )
    .await?;
    let mut response = serde_json::to_value(resp)
        .map_err(|e| AppError::Internal(format!("sérialisation achat : {e}")))?;
    if let Value::Object(map) = &mut response {
        map.insert("margin_warnings".into(), json!(margin_warnings));
    }
    idempotency_repo::store_response(&mut tx, auth.id(), key, &response).await?;
    tx.commit().await?;
    Ok((true, response))
}

async fn load(conn: &mut PgConnection, id: Uuid) -> AppResult<PurchaseResponse> {
    let purchase = repo::find_purchase(conn, id)
        .await?
        .ok_or_else(purchase_not_found)?;
    Ok(PurchaseResponse {
        lines: repo::lines(conn, id).await?,
        ledger: repo::ledger_for_purchase(conn, id).await?,
        containers: container_repo::movements_for(conn, "purchase", &id.to_string()).await?,
        purchase,
    })
}

pub async fn get(state: &AppState, auth: &AuthUser, id: Uuid) -> AppResult<PurchaseResponse> {
    let mut conn = state.db.acquire().await?;
    let resp = load(&mut conn, id).await?;
    drop(conn);
    // 404 plutôt que 403 : ne pas révéler l'existence d'un achat d'un autre dépôt.
    auth.ensure_depot_access(state, resp.purchase.purchase.depot_id)
        .await
        .map_err(|_| purchase_not_found())?;
    Ok(resp)
}

pub async fn list(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    p: PurchaseListParams,
) -> AppResult<Page<PurchaseSummary>> {
    auth.ensure_depot_access(state, depot_id).await?;
    let limit = p.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let offset = p.offset.unwrap_or(0).max(0);
    let items = repo::list_purchases(
        &state.db,
        PurchaseFilter {
            depot_id,
            from: p.from,
            to: p.to,
            supplier_id: p.supplier_id,
            like: p
                .q
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| like_pattern(&s.chars().take(100).collect::<String>())),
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn d(s: &str) -> Decimal {
        Decimal::from_str(s).unwrap_or_default()
    }

    fn pay(method: PaymentMethod, amount: &str) -> PaymentIn {
        PaymentIn {
            method,
            amount: d(amount),
            reference: None,
        }
    }

    #[test]
    fn line_total_is_exact() -> AppResult<()> {
        assert_eq!(line_total(d("4500.0001"), 3)?, d("13500.0003"));
        Ok(())
    }

    #[test]
    fn payments_rules() -> AppResult<()> {
        use PaymentMethod::*;
        let (_, paid) =
            validate_payments(&[pay(Cash, "100"), pay(BankTransfer, "900")], d("1000"))?;
        assert_eq!(paid, d("1000"));
        assert_eq!(validate_payments(&[], d("1000"))?.1, Decimal::ZERO);
        assert!(
            validate_payments(&[pay(Cash, "1001")], d("1000")).is_err(),
            "trop-perçu"
        );
        assert!(
            validate_payments(&[pay(Credit, "10")], d("1000")).is_err(),
            "credit"
        );
        assert!(
            validate_payments(&[pay(Cash, "0")], d("1000")).is_err(),
            "zéro"
        );
        Ok(())
    }
}
