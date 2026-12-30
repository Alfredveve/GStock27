//! Ventes POS (comptant ou à crédit) : une seule transaction pour numérotation, sorties de stock
//! (déconditionnement compris), lignes, paiements et réponse idempotente.
use chrono::{DateTime, Datelike, Utc};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use uuid::Uuid;

use crate::services::margin;
use crate::{
    dto::{
        common::{DEFAULT_LIMIT, MAX_LIMIT, Page, money, required_text},
        sale::{
            CancelSale, CreatePayment, CreateSale, SaleListParams, SaleResponse, SaleStatusParam,
            WalkInCustomer,
        },
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::{
        container::ContainerMovementType,
        sale::{PaymentMethod, PriceType, SaleContainer, SaleSummary},
        stock::MovementType,
        user::Role,
    },
    repositories::{
        audit_repo::{self, AuditEntry},
        catalog_repo,
        idempotency_repo::{self, Claim},
        quote_repo,
        sale_repo::{self as repo, NewLine, NewSale, SaleFilter, SellablePackaging},
        settings_repo,
        stock_repo::{self, PackagingInfo},
    },
    services::{
        cash_service,
        container_service::{self, ApplyCtx, ContainerDelta, Party},
        customer_service, quote_service,
        stock_service::{self, MoveCtx, Valuation},
    },
    state::AppState,
};

const MAX_LINES: usize = 200;
const MAX_LINE_QTY: i64 = 100_000;
const MAX_PAYMENTS: usize = 10;
const DISCOUNTERS: &[Role] = &[Role::Admin, Role::Superuser];
const CANCELLERS: &[Role] = &[Role::Admin, Role::Superuser];
/// Fenêtre d'acceptation d'un ancien prix envoyé par une caisse hors ligne.
const OFFLINE_PRICE_WINDOW_HOURS: i64 = 36;

fn overflow() -> AppError {
    AppError::BadRequest("quantité ou montant hors limites".into())
}

/// Montant de ligne = prix × quantité − remise (remise ≤ brut).
pub fn line_total(unit_price: Decimal, quantity: i64, discount: Decimal) -> AppResult<Decimal> {
    let gross = unit_price
        .checked_mul(Decimal::from(quantity))
        .ok_or_else(overflow)?;
    if discount > gross {
        return Err(AppError::BadRequest(
            "remise supérieure au montant de la ligne".into(),
        ));
    }
    Ok(gross - discount)
}

/// Contrôle des paiements : total payé ≥ total ; la monnaie n'est rendue que sur les espèces.
/// Renvoie (payé, monnaie rendue).
pub fn settle(
    total: Decimal,
    payments: &[(PaymentMethod, Decimal)],
) -> AppResult<(Decimal, Decimal)> {
    let mut paid = Decimal::ZERO;
    let mut cash = Decimal::ZERO;
    for (m, a) in payments {
        paid = paid.checked_add(*a).ok_or_else(overflow)?;
        if *m == PaymentMethod::Cash {
            cash = cash.checked_add(*a).ok_or_else(overflow)?;
        }
    }
    if paid < total {
        return Err(AppError::BadRequest(format!(
            "paiement insuffisant : {} payé pour un total de {}",
            paid.normalize(),
            total.normalize()
        )));
    }
    // Hors espèces = au plus le reste dû après les espèces : un trop-perçu n'est jamais un
    // paiement hors espèces, seulement de la monnaie rendue sur la part espèces.
    let non_cash = paid - cash;
    let open_for_non_cash = (total - cash).max(Decimal::ZERO);
    if non_cash > open_for_non_cash {
        return Err(AppError::BadRequest(
            "paiement hors espèces supérieur au reste dû après les espèces".into(),
        ));
    }
    let change = paid - total;
    if change > cash {
        return Err(AppError::BadRequest(
            "trop-perçu : la monnaie ne peut être rendue que sur un paiement en espèces".into(),
        ));
    }
    Ok((paid, change))
}

/// Espèces réellement conservées : Σ paiements espèces − monnaie rendue.
pub fn net_cash(payments: &[(PaymentMethod, Decimal)], change_due: Decimal) -> Decimal {
    payments
        .iter()
        .filter(|(m, _)| *m == PaymentMethod::Cash)
        .map(|(_, a)| *a)
        .sum::<Decimal>()
        - change_due
}

/// Part de la vente portée au compte client.
pub fn credit_total(payments: &[(PaymentMethod, Decimal)]) -> Decimal {
    payments
        .iter()
        .filter(|(m, _)| *m == PaymentMethod::Credit)
        .map(|(_, a)| *a)
        .sum()
}

/// Emballages d'une vente par emballage : partis (`out`), rendus en échange (`returned`).
/// Client identifié : aucune consigne (le solde d'emballages porte la différence).
/// Vente anonyme : rendus ≤ partis, consigne = (partis − rendus) × prix de consigne.
pub fn plan_containers(
    sale_id: Uuid,
    out: &BTreeMap<Uuid, i64>,
    returned: &BTreeMap<Uuid, i64>,
    prices: &HashMap<Uuid, Decimal>,
    identified: bool,
) -> AppResult<Vec<SaleContainer>> {
    let ids: BTreeSet<Uuid> = out.keys().chain(returned.keys()).copied().collect();
    ids.into_iter()
        .map(|container_id| {
            let o = out.get(&container_id).copied().unwrap_or(0);
            let r = returned.get(&container_id).copied().unwrap_or(0);
            let deposit_quantity = if identified {
                0
            } else if r > o {
                return Err(AppError::BadRequest(
                    "vente sans client : vides rendus supérieurs aux emballages vendus".into(),
                ));
            } else {
                o - r
            };
            let deposit_price = prices.get(&container_id).copied().unwrap_or(Decimal::ZERO);
            Ok(SaleContainer {
                sale_id,
                container_id,
                quantity_out: o,
                quantity_returned: r,
                deposit_quantity,
                deposit_price,
                deposit_amount: deposit_price
                    .checked_mul(Decimal::from(deposit_quantity))
                    .ok_or_else(overflow)?,
            })
        })
        .collect()
}

fn delta(
    container_id: Uuid,
    kind: ContainerMovementType,
    empty_delta: i64,
    party_delta: i64,
) -> ContainerDelta {
    ContainerDelta {
        container_id,
        kind,
        empty_delta,
        party_delta,
        spill_to_empties: false,
    }
}

/// Client de passage : téléphone ramené aux chiffres (6 à 15), nom facultatif (200 caractères).
fn walk_in_identity(w: &WalkInCustomer) -> AppResult<(String, Option<String>)> {
    let valid_chars = w
        .phone
        .chars()
        .all(|c| c.is_ascii_digit() || " +-.()".contains(c));
    let digits: String = w.phone.chars().filter(|c| c.is_ascii_digit()).collect();
    if !valid_chars || !(6..=15).contains(&digits.len()) {
        return Err(AppError::WalkInPhoneRequired);
    }
    let name = w
        .name
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .map(|n| n.chars().take(200).collect::<String>());
    Ok((digits, name))
}

fn validate_payments(payments: &[CreatePayment]) -> AppResult<Vec<(PaymentMethod, Decimal)>> {
    if payments.len() > MAX_PAYMENTS {
        return Err(AppError::BadRequest(format!(
            "{MAX_PAYMENTS} paiements maximum"
        )));
    }
    payments
        .iter()
        .map(|p| {
            let a = money::validate("payments.amount", p.amount)?;
            if a.is_zero() {
                return Err(AppError::BadRequest("payments.amount doit être > 0".into()));
            }
            Ok((p.method, a))
        })
        .collect()
}

pub async fn create(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    req: CreateSale,
) -> AppResult<(bool, Value)> {
    create_inner(state, auth, depot_id, req, None, None).await
}

/// Métadonnées d'une vente encaissée hors ligne (`sync/push`).
pub struct OfflineMeta {
    pub offline_ref: String,
    pub client_created_at: DateTime<Utc>,
    /// Prix unitaire affiché sur l'appareil, par ligne (même ordre que `CreateSale.lines`).
    pub unit_prices: Vec<Decimal>,
}

/// Vente POS, ou transformation d'un devis (`quote_id`) : prix et remises du devis, verrouillé
/// et marqué transformé dans la même transaction. Vente hors ligne (`offline`) : prix envoyés
/// vérifiés, stock insuffisant accepté (solde négatif, manque par ligne), vente marquée.
pub(crate) async fn create_inner(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    req: CreateSale,
    quote_id: Option<Uuid>,
    offline: Option<&OfflineMeta>,
) -> AppResult<(bool, Value)> {
    auth.ensure_depot_access(state, depot_id).await?;
    if offline.is_some_and(|o| o.unit_prices.len() != req.lines.len()) {
        return Err(AppError::Internal("prix hors ligne incomplets".into()));
    }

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
    let mut discounts = Vec::with_capacity(req.lines.len());
    for l in &req.lines {
        if !(1..=MAX_LINE_QTY).contains(&l.quantity) {
            return Err(AppError::BadRequest(format!(
                "quantité entre 1 et {MAX_LINE_QTY}"
            )));
        }
        let d = money::validate_opt("discount", l.discount)?.unwrap_or(Decimal::ZERO);
        if !d.is_zero() {
            auth.require_role(DISCOUNTERS)?;
        }
        discounts.push(d);
    }
    let walk_in = match (req.customer_id, req.walk_in.as_ref()) {
        (Some(_), Some(_)) => {
            return Err(AppError::BadRequest(
                "customer_id et walk_in sont exclusifs".into(),
            ));
        }
        (None, None) => return Err(AppError::CustomerRequired),
        (None, Some(w)) => Some(walk_in_identity(w)?),
        (Some(_), None) => None,
    };
    let payments = validate_payments(&req.payments)?;
    let credit = credit_total(&payments);
    if credit > Decimal::ZERO && req.customer_id.is_none() {
        return Err(AppError::BadRequest(
            "customer_id obligatoire pour une vente à crédit".into(),
        ));
    }
    let notes = req
        .notes
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .map(|n| n.chars().take(500).collect::<String>());
    let (ret_direct, ret_packaged) =
        container_service::split_lines(&req.containers_returned, false)?;

    let request = json!({ "depot_id": depot_id, "quote_id": quote_id, "body": &req });
    let scope = if quote_id.is_some() {
        "quote.convert"
    } else {
        "sale.create"
    };
    let mut tx = state.db.begin().await?;
    match idempotency_repo::claim(&mut tx, auth.id(), key, scope, &request).await? {
        Claim::New => {}
        Claim::Replay(Some(stored)) => return Ok((false, stored)),
        Claim::Replay(None) => {
            return Err(AppError::Conflict(
                "idempotency_key déjà utilisée pour une autre requête".into(),
            ));
        }
    }
    stock_service::ensure_active_depot(&mut tx, depot_id).await?;
    let frozen = match quote_id {
        Some(id) => Some(quote_service::lock_for_sale(&mut tx, id, depot_id, &req).await?),
        None => None,
    };

    // Prix catalogue (aucune saisie libre de prix au POS).
    let ids: Vec<Uuid> = req.lines.iter().map(|l| l.packaging_id).collect();
    let pks: HashMap<Uuid, SellablePackaging> = repo::sellable_packagings(&mut tx, &ids)
        .await?
        .into_iter()
        .map(|p| (p.packaging_id, p))
        .collect();

    struct Priced<'a> {
        line_no: i32,
        pk: &'a SellablePackaging,
        quantity: i64,
        unit_price: Decimal,
        discount: Decimal,
        line_total: Decimal,
        price_mismatch: bool,
    }
    let mut priced = Vec::with_capacity(req.lines.len());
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
        let (catalog_price, discount) = match &frozen {
            // Devis : prix et remise garantis (remise déjà accordée par un Admin/Superuser).
            Some(f) => f
                .get(i)
                .copied()
                .ok_or_else(|| AppError::Internal("ligne de devis manquante".into()))?,
            None => (
                match req.price_type.for_line(pk.is_base) {
                    PriceType::Retail => pk.price_retail,
                    PriceType::Wholesale => pk.price_wholesale,
                    PriceType::Mixed => None,
                }
                .ok_or_else(|| {
                    AppError::BadRequest(format!("prix non défini pour : {}", pk.name))
                })?,
                discount,
            ),
        };
        let (unit_price, price_mismatch) = match offline {
            Some(o) => {
                // Prix affiché hors ligne : actuel, ou en vigueur dans les 36 dernières heures
                // (coupure < 1 jour) ; jamais un prix arbitraire.
                let sent = o.unit_prices.get(i).copied().unwrap_or_default();
                if sent == catalog_price {
                    (sent, false)
                } else if frozen.is_none()
                    && catalog_repo::price_seen_since(
                        &mut tx,
                        pk.packaging_id,
                        req.price_type.for_line(pk.is_base),
                        sent,
                        Utc::now() - chrono::Duration::hours(OFFLINE_PRICE_WINDOW_HOURS),
                    )
                    .await?
                {
                    (sent, true)
                } else {
                    return Err(AppError::PriceUnknown(format!(
                        "prix hors ligne non reconnu pour : {}",
                        pk.name
                    )));
                }
            }
            None => (catalog_price, false),
        };
        let total = line_total(unit_price, l.quantity, discount)?;
        subtotal = subtotal
            .checked_add(total + discount)
            .ok_or_else(overflow)?;
        discount_total = discount_total.checked_add(discount).ok_or_else(overflow)?;
        priced.push(Priced {
            line_no: i32::try_from(i + 1).map_err(|_| overflow())?,
            pk,
            quantity: l.quantity,
            unit_price,
            discount,
            line_total: total,
            price_mismatch,
        });
    }
    let total = subtotal - discount_total;

    // Consignes : emballages contenus dans les articles vendus, vides rendus en échange.
    let sold: Vec<(Uuid, i64)> = priced
        .iter()
        .map(|p| (p.pk.packaging_id, p.quantity))
        .collect();
    let (out, _) = container_service::expand(&mut tx, &sold).await?;
    let returned = container_service::resolve_lines(&mut tx, ret_direct, &ret_packaged).await?;
    let container_ids: Vec<Uuid> = out
        .keys()
        .chain(returned.keys())
        .copied()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let deposit_prices = container_service::prices(&mut tx, &container_ids).await?;
    // sale_id fixé après insertion de la vente.
    let mut containers = plan_containers(
        Uuid::nil(),
        &out,
        &returned,
        &deposit_prices,
        req.customer_id.is_some(),
    )?;
    let deposit_total = containers
        .iter()
        .try_fold(Decimal::ZERO, |acc, c| acc.checked_add(c.deposit_amount))
        .ok_or_else(overflow)?;
    let due = total.checked_add(deposit_total).ok_or_else(overflow)?;
    let (paid_total, change_due) = settle(due, &payments)?;
    let net_cash = net_cash(&payments, change_due);

    let period = Utc::now().year();
    let seq = repo::next_number(&mut tx, depot_id, "sale", period).await?;
    let number = format!(
        "{}-V{period}-{seq:06}",
        repo::depot_code(&mut tx, depot_id).await?
    );
    let operation_id = Uuid::new_v4();
    // Client de passage : fiche par téléphone, créée si absente (ordre : stock avant ce verrou).
    let walk_in_id = match &walk_in {
        Some((digits, name)) => {
            Some(customer_service::walk_in_customer(&mut tx, digits, name.as_deref()).await?)
        }
        None => None,
    };
    let sale_id = repo::insert_sale(
        &mut tx,
        NewSale {
            depot_id,
            number: &number,
            seller_id: auth.id(),
            price_type: req.price_type.as_str(),
            subtotal,
            discount_total,
            total,
            paid_total,
            change_due,
            stock_operation_id: operation_id,
            notes: notes.as_deref(),
            customer_id: req.customer_id.or(walk_in_id),
            deposit_total,
            walk_in: walk_in.is_some(),
        },
    )
    .await?;
    for c in &mut containers {
        c.sale_id = sale_id;
    }
    if let Some(id) = quote_id {
        quote_repo::mark_converted(&mut tx, id, sale_id, auth.id()).await?;
    }
    if let Some(o) = offline {
        if repo::offline_ref_taken(&mut tx, depot_id, &o.offline_ref).await? {
            return Err(AppError::Conflict(format!(
                "référence hors ligne déjà utilisée : {}",
                o.offline_ref
            )));
        }
        repo::set_offline(&mut tx, sale_id, &o.offline_ref, o.client_created_at).await?;
    }

    // Seuil de réserve : la vente ne peut pas faire descendre le stock sous le seuil du produit,
    // Admin compris. Verrou par produit, dans l'ordre des produits (comme les sorties ci-dessous).
    let mut sold_by_product: BTreeMap<Uuid, (i64, String)> = BTreeMap::new();
    for p in priced.iter().filter(|p| p.pk.track_stock) {
        let base = p
            .quantity
            .checked_mul(i64::from(p.pk.units_per_package))
            .ok_or_else(overflow)?;
        let entry = sold_by_product
            .entry(p.pk.product_id)
            .or_insert_with(|| (0, p.pk.product_name.clone()));
        entry.0 = entry.0.checked_add(base).ok_or_else(overflow)?;
    }
    for (product_id, (sold_base, name)) in &sold_by_product {
        let (quantity_base, threshold) =
            stock_repo::lock_level(&mut tx, depot_id, *product_id).await?;
        // Hors ligne, la vente est déjà faite : le seuil ne la refuse pas (stock négatif accepté, cf. remove_stock_allowing_shortage).
        if let Some(min) =
            threshold.filter(|min| offline.is_none() && quantity_base - sold_base < *min)
        {
            let sellable = (quantity_base - min).max(0);
            return Err(AppError::BelowThreshold(format!(
                "seuil atteint pour « {name} » : {sellable} unité(s) vendable(s) au-dessus du seuil de {min} (stock {quantity_base})"
            )));
        }
    }

    // Sorties de stock par produit (ordre déterministe → pas d'interblocage entre POS).
    let sale_ref = sale_id.to_string();
    let ctx = MoveCtx {
        operation_id,
        depot_id,
        user_id: Some(auth.id()),
        movement_type: MovementType::Sale,
        reference_type: Some("sale"),
        reference_id: Some(&sale_ref),
        reason: None,
    };
    let mut order: Vec<&Priced> = priced.iter().collect();
    order.sort_by_key(|p| (p.pk.product_id, p.line_no));
    let mut cost_total = Decimal::ZERO;
    let mut shortages = Vec::new();
    // Marge : contrôle à chaque vente. Hors ligne, la vente est déjà conclue : pas de refus,
    // la perte et les avertissements sont tracés dans l'audit `sale.offline_sync`.
    let global_margin = settings_repo::margin(&mut tx).await?;
    let mut losses = Vec::new();
    let mut margin_warnings = Vec::new();
    for p in order {
        let factor = i64::from(p.pk.units_per_package);
        let mut shortage_base = 0;
        let cost_amount = if p.pk.track_stock {
            let info = PackagingInfo {
                packaging_id: p.pk.packaging_id,
                product_id: p.pk.product_id,
                units_per_package: p.pk.units_per_package,
                packaging_active: p.pk.packaging_active,
                track_stock: true,
                product_active: p.pk.product_active,
            };
            if offline.is_some() {
                let r =
                    stock_service::remove_stock_allowing_shortage(&mut tx, &ctx, &info, p.quantity)
                        .await?;
                shortage_base = r.shortage_base;
                if shortage_base > 0 {
                    shortages.push(json!({
                        "product_id": p.pk.product_id,
                        "packaging_id": p.pk.packaging_id,
                        "missing_base": shortage_base,
                    }));
                }
                r.value_out
            } else {
                let ms = stock_service::remove_stock(&mut tx, &ctx, &info, p.quantity).await?;
                -ms.iter().map(|m| m.value_delta).sum::<Decimal>()
            }
        } else {
            Decimal::ZERO // service : pas de stock, pas de coût
        };
        if p.pk.track_stock {
            let global = global_margin;
            // Comparaison au niveau de la ligne, après remise (total de ligne contre coût de ligne) :
            // aucune division, donc aucun arrondi. Une remise qui fait passer la ligne sous le coût
            // est une vente à perte, comme un prix catalogue bas.
            let revenue = p.line_total;
            let line = json!({
                "packaging_id": p.pk.packaging_id,
                "product_name": p.pk.product_name,
                "name": p.pk.name,
                "unit_price": p.unit_price,
                "line_cost": cost_amount,
            });
            if margin::is_loss(revenue, cost_amount) {
                losses.push(line);
            } else {
                let threshold = margin::effective_threshold(p.pk.margin_threshold, global);
                if margin::is_below_threshold(revenue, cost_amount, threshold) {
                    margin_warnings.push(line);
                }
            }
        }
        cost_total = cost_total.checked_add(cost_amount).ok_or_else(overflow)?;
        repo::insert_line(
            &mut tx,
            NewLine {
                sale_id,
                line_no: p.line_no,
                product_id: p.pk.product_id,
                packaging_id: p.pk.packaging_id,
                quantity: p.quantity,
                quantity_base: p.quantity.checked_mul(factor).ok_or_else(overflow)?,
                unit_price: p.unit_price,
                discount: p.discount,
                line_total: p.line_total,
                cost_amount,
                shortage_base,
                price_mismatch: p.price_mismatch,
            },
        )
        .await?;
    }
    if !losses.is_empty() && offline.is_none() {
        auth.require_role(&[Role::Admin])?;
        let reason = req
            .loss_override_reason
            .as_deref()
            .map(str::trim)
            .filter(|r| !r.is_empty())
            .ok_or_else(|| {
                let names: Vec<String> = losses
                    .iter()
                    .filter_map(|l| {
                        Some(format!(
                            "{} ({})",
                            l["product_name"].as_str()?,
                            l["name"].as_str()?
                        ))
                    })
                    .collect();
                AppError::SaleAtLoss(format!(
                    "vente à perte : {} vendu sous son coût moyen, motif de dérogation requis",
                    names.join(", ")
                ))
            })?;
        audit_repo::insert(
            &mut tx,
            AuditEntry {
                user_id: Some(auth.id()),
                depot_id: Some(depot_id),
                action: "sale.loss_override",
                entity_type: "sale",
                entity_id: Some(sale_ref.clone()),
                old_values: None,
                new_values: Some(json!({ "number": number, "lines": losses })),
                reason: Some(reason),
                ip_address: None,
            },
        )
        .await?;
    }
    repo::set_cost_total(&mut tx, sale_id, cost_total).await?;
    // Ordre des verrous : stock → client → emballages → caisse (identique à l'annulation).
    if let Some(customer_id) = req.customer_id {
        let customer = customer_service::lock_for_sale(&mut tx, customer_id).await?;
        if credit > Decimal::ZERO {
            customer_service::charge_sale(&mut tx, &customer, depot_id, sale_id, auth.id(), credit)
                .await?;
        }
    }
    if !containers.is_empty() {
        let mut deltas = Vec::with_capacity(containers.len() * 2);
        for c in &containers {
            if req.customer_id.is_some() {
                // Sortie d'abord, puis retour : le solde intermédiaire couvre l'échange.
                deltas.push(delta(
                    c.container_id,
                    ContainerMovementType::CustomerOut,
                    0,
                    c.quantity_out,
                ));
                deltas.push(delta(
                    c.container_id,
                    ContainerMovementType::CustomerReturn,
                    c.quantity_returned,
                    -c.quantity_returned,
                ));
            } else {
                deltas.push(delta(
                    c.container_id,
                    ContainerMovementType::Exchange,
                    c.quantity_returned,
                    0,
                ));
            }
        }
        container_service::apply_deltas(
            &mut tx,
            &ApplyCtx {
                operation_id,
                depot_id,
                party: req.customer_id.map_or(Party::None, Party::Customer),
                reference_type: Some("sale"),
                reference_id: Some(&sale_ref),
                user_id: auth.id(),
                reason: None,
            },
            deltas,
        )
        .await?;
        for c in &containers {
            repo::insert_container(&mut tx, c).await?;
        }
    }
    // Espèces nettes (payé en espèces − monnaie rendue) : session de caisse du vendeur obligatoire.
    if net_cash > Decimal::ZERO {
        let session =
            cash_service::record_sale(&mut tx, auth.id(), depot_id, sale_id, net_cash).await?;
        repo::set_cash_session(&mut tx, sale_id, session).await?;
    }
    for (p, (method, amount)) in req.payments.iter().zip(&payments) {
        let reference = p
            .reference
            .as_deref()
            .map(str::trim)
            .filter(|r| !r.is_empty());
        repo::insert_payment(&mut tx, sale_id, method.as_str(), *amount, reference).await?;
    }

    if let Some(o) = offline {
        let mismatches: Vec<Uuid> = priced
            .iter()
            .filter(|p| p.price_mismatch)
            .map(|p| p.pk.packaging_id)
            .collect();
        audit_repo::insert(
            &mut tx,
            AuditEntry {
                user_id: Some(auth.id()),
                depot_id: Some(depot_id),
                action: "sale.offline_sync",
                entity_type: "sale",
                entity_id: Some(sale_ref.clone()),
                old_values: None,
                new_values: Some(json!({
                    "number": number,
                    "offline_ref": o.offline_ref,
                    "client_created_at": o.client_created_at,
                    "shortages": shortages,
                    "price_mismatches": mismatches,
                    "losses": losses,
                    "margin_warnings": margin_warnings,
                })),
                reason: None,
                ip_address: None,
            },
        )
        .await?;
    }

    let mut response = serde_json::to_value(load(&mut tx, sale_id).await?)
        .map_err(|e| AppError::Internal(format!("sérialisation vente : {e}")))?;
    if let Value::Object(map) = &mut response {
        map.insert("margin_warnings".into(), json!(margin_warnings));
        // Hors ligne : aucune dérogation appliquée, la perte est seulement tracée (audit).
        let overrides = if offline.is_none() {
            losses.clone()
        } else {
            Vec::new()
        };
        map.insert("loss_overrides".into(), json!(overrides));
    }
    idempotency_repo::store_response(&mut tx, auth.id(), key, &response).await?;
    tx.commit().await?;
    Ok((true, response))
}

/// Annulation : remet en stock chaque ligne stockée dans son conditionnement d'origine,
/// valorisée à son coût d'origine exact (`cost_amount`), et journalise l'action.
/// Espèces remboursées depuis la caisse de l'annulateur ; part à crédit recréditée au client.
pub async fn cancel(
    state: &AppState,
    auth: &AuthUser,
    id: Uuid,
    req: CancelSale,
) -> AppResult<SaleResponse> {
    auth.require_role(CANCELLERS)?;
    let reason = required_text("reason", &req.reason, 500)?;

    let mut tx = state.db.begin().await?;
    let not_found = || AppError::NotFound("vente introuvable".into());
    let (depot_id, status) = repo::lock(&mut tx, id).await?.ok_or_else(not_found)?;
    auth.ensure_depot_access(state, depot_id)
        .await
        .map_err(|_| not_found())?;
    if status == "cancelled" {
        return Err(AppError::Conflict("vente déjà annulée".into()));
    }
    // Une vente avec retours ne s'annule plus (sinon double remise en stock / remboursement).
    if crate::repositories::invoice_repo::id_for_sale(&mut tx, id)
        .await?
        .is_some()
    {
        return Err(AppError::Conflict(
            "vente facturée : annulation impossible, utilisez un retour".into(),
        ));
    }
    if crate::repositories::sale_return_repo::has_returns(&mut tx, id).await? {
        return Err(AppError::Conflict(
            "vente avec retours : annulation impossible, retournez les lignes restantes".into(),
        ));
    }

    let before = load(&mut tx, id).await?;
    let sale_ref = id.to_string();
    let ctx = MoveCtx {
        operation_id: Uuid::new_v4(),
        depot_id,
        user_id: Some(auth.id()),
        movement_type: MovementType::SaleCancel,
        reference_type: Some("sale"),
        reference_id: Some(&sale_ref),
        reason: Some(&reason),
    };
    // Lignes de services : pas de mouvement (aucune sortie à l'origine).
    let stocked: Vec<Uuid> = sqlx::query_scalar(
        "SELECT DISTINCT product_id FROM stock_movements \
         WHERE reference_type = 'sale' AND reference_id = $1 AND movement_type = 'sale'",
    )
    .bind(&sale_ref)
    .fetch_all(&mut *tx)
    .await?;
    let mut lines: Vec<_> = before
        .lines
        .iter()
        .filter(|l| stocked.contains(&l.product_id))
        .collect();
    lines.sort_by_key(|l| (l.product_id, l.line_no));
    for l in lines {
        let units = l
            .quantity_base
            .checked_div(l.quantity)
            .and_then(|u| i32::try_from(u).ok())
            .ok_or_else(|| AppError::Internal("facteur de ligne invalide".into()))?;
        // Pas de contrôle « actif » : un conditionnement désactivé depuis doit pouvoir revenir.
        let pk = PackagingInfo {
            packaging_id: l.packaging_id,
            product_id: l.product_id,
            units_per_package: units,
            packaging_active: true,
            track_stock: true,
            product_active: true,
        };
        stock_service::add_stock(
            &mut tx,
            &ctx,
            &pk,
            l.quantity,
            Valuation::Total(l.cost_amount),
        )
        .await?;
    }

    // Remboursement des espèces nettes depuis la session ouverte de la personne qui annule.
    // Les paiements non-espèces (mobile money, carte, virement) se remboursent hors caisse.
    let cash_paid: Vec<(PaymentMethod, Decimal)> = before
        .payments
        .iter()
        .filter(|p| p.method == PaymentMethod::Cash.as_str())
        .map(|p| (PaymentMethod::Cash, p.amount))
        .collect();
    let credit = before
        .payments
        .iter()
        .filter(|p| p.method == PaymentMethod::Credit.as_str())
        .map(|p| p.amount)
        .sum::<Decimal>();
    // Passage : pas de grand livre ni de solde de vides (comme une vente sans compte).
    let account_customer = before.sale.customer_id.filter(|_| !before.sale.walk_in);
    if let Some(customer_id) = account_customer
        && credit > Decimal::ZERO
    {
        customer_service::reverse_sale(
            &mut tx,
            customer_id,
            depot_id,
            id,
            auth.id(),
            credit,
            &reason,
        )
        .await?;
    }
    // Emballages : on rend les vides reçus en échange et on retire du solde client ce qui était
    // parti (les pleins reviennent avec le stock). Si le client a déjà rendu ces emballages en
    // vides, le manque est repris sur les vides du dépôt. La consigne en espèces est remboursée
    // avec les espèces de la vente.
    if !before.containers.is_empty() {
        let deltas = before
            .containers
            .iter()
            .map(|c| ContainerDelta {
                container_id: c.container_id,
                kind: ContainerMovementType::SaleCancel,
                empty_delta: -c.quantity_returned,
                party_delta: if account_customer.is_some() {
                    c.quantity_returned - c.quantity_out
                } else {
                    0
                },
                spill_to_empties: true,
            })
            .collect();
        container_service::apply_deltas(
            &mut tx,
            &ApplyCtx {
                operation_id: ctx.operation_id,
                depot_id,
                party: account_customer.map_or(Party::None, Party::Customer),
                reference_type: Some("sale"),
                reference_id: Some(&sale_ref),
                user_id: auth.id(),
                reason: Some(&reason),
            },
            deltas,
        )
        .await?;
    }
    let refund = net_cash(&cash_paid, before.sale.change_due);
    if refund > Decimal::ZERO {
        cash_service::record_refund(&mut tx, auth.id(), depot_id, id, refund, &reason).await?;
    }

    repo::mark_cancelled(&mut tx, id, auth.id(), &reason).await?;
    audit_repo::insert(
        &mut tx,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: Some(depot_id),
            action: "sale.cancel",
            entity_type: "sale",
            entity_id: Some(sale_ref.clone()),
            old_values: Some(json!({
                "status": before.sale.status, "number": before.sale.number,
                "total": before.sale.total, "cost_total": before.sale.cost_total,
                "payments": before.payments,
            })),
            new_values: Some(
                json!({ "status": "cancelled", "stock_operation_id": ctx.operation_id }),
            ),
            reason: Some(&reason),
            ip_address: None,
        },
    )
    .await?;
    let after = load(&mut tx, id).await?;
    tx.commit().await?;
    Ok(after)
}

async fn load(conn: &mut sqlx::PgConnection, id: Uuid) -> AppResult<SaleResponse> {
    let sale = repo::find(conn, id)
        .await?
        .ok_or_else(|| AppError::NotFound("vente introuvable".into()))?;
    Ok(SaleResponse {
        names: repo::names(conn, id).await?,
        lines: repo::lines(conn, id).await?,
        payments: repo::payments(conn, id).await?,
        containers: repo::containers(conn, id).await?,
        sale,
    })
}

pub async fn get(state: &AppState, auth: &AuthUser, id: Uuid) -> AppResult<SaleResponse> {
    let mut conn = state.db.acquire().await?;
    let resp = load(&mut conn, id).await?;
    drop(conn);
    // 404 plutôt que 403 : ne pas révéler l'existence d'une vente d'un autre dépôt.
    auth.ensure_depot_access(state, resp.sale.depot_id)
        .await
        .map_err(|_| AppError::NotFound("vente introuvable".into()))?;
    Ok(resp)
}

pub async fn list(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    p: SaleListParams,
) -> AppResult<Page<SaleSummary>> {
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
        SaleFilter {
            depot_id,
            from: p.from,
            to: p.to,
            seller_id: p.seller_id,
            status: p.status.map(SaleStatusParam::as_str),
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn d(s: &str) -> Decimal {
        Decimal::from_str(s).unwrap_or_default()
    }

    #[test]
    fn line_total_with_discount() -> AppResult<()> {
        assert_eq!(line_total(d("650"), 3, d("50"))?, d("1900"));
        assert_eq!(
            line_total(d("0.1"), 3, Decimal::ZERO)?,
            d("0.3"),
            "exact, pas de flottant"
        );
        assert!(line_total(d("650"), 1, d("651")).is_err());
        Ok(())
    }

    #[test]
    fn settle_payments() -> AppResult<()> {
        use PaymentMethod::*;
        assert_eq!(
            settle(d("1900"), &[(Cash, d("2000"))])?,
            (d("2000"), d("100"))
        );
        assert_eq!(
            settle(d("1900"), &[(MobileMoney, d("900")), (Cash, d("1000"))])?,
            (d("1900"), d("0"))
        );
        assert!(
            settle(d("1900"), &[(MobileMoney, d("1000")), (Cash, d("1000"))]).is_err(),
            "hors espèces > reste dû après espèces"
        );
        assert!(
            settle(
                d("2215000"),
                &[(Cash, d("2215000")), (MobileMoney, d("2215000"))]
            )
            .is_err(),
            "cas de la facture : 2 215 000 espèces + 2 215 000 mobile money"
        );
        assert!(
            settle(d("1900"), &[(Cash, d("1000"))]).is_err(),
            "insuffisant"
        );
        assert!(
            settle(d("1900"), &[(Card, d("2000"))]).is_err(),
            "monnaie sur carte"
        );
        assert!(
            settle(d("1900"), &[(Card, d("1950")), (Cash, d("10"))]).is_err(),
            "monnaie > espèces"
        );
        Ok(())
    }
}
