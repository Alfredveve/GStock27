//! Caisse hors ligne : application des ventes envoyées par lots (`sync/push`).
//! Chaque opération passe par `sale_service::create_inner` en mode hors ligne, dans sa propre
//! transaction : une vente rejetée ne bloque pas les suivantes.
use chrono::Utc;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use uuid::Uuid;

use crate::{
    dto::{
        sale::{CreateSale, CreateSaleLine},
        sync::{
            Shortage, SnapshotBalance, SnapshotContainer, SnapshotCustomer, SnapshotDepot,
            SnapshotPackaging, SnapshotProduct, SnapshotQty, SnapshotStock, SnapshotUser,
            SyncError, SyncOperation, SyncPush, SyncPushResponse, SyncResult, SyncSnapshot,
            SyncStatus,
        },
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::sale::PaymentMethod,
    repositories::{
        audit_repo::{self, AuditEntry},
        sync_repo::{self as repo, ContainerLink},
    },
    services::sale_service::{self, OfflineMeta},
    state::AppState,
};

pub const MAX_OPERATIONS: usize = 50;

pub async fn push(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    req: SyncPush,
) -> AppResult<SyncPushResponse> {
    if req.operations.is_empty() || req.operations.len() > MAX_OPERATIONS {
        return Err(AppError::BadRequest(format!(
            "1 à {MAX_OPERATIONS} opérations par envoi"
        )));
    }
    auth.ensure_depot_access(state, depot_id).await?;
    let mut results = Vec::with_capacity(req.operations.len());
    for op in req.operations {
        let operation_id = op.operation_id;
        // Trace conservée avant consommation : une vente encaissée refusée définitivement
        // doit rester visible du gérant (journal d'audit), pas seulement sur l'appareil.
        let trace = json!({
            "operation_id": operation_id,
            "offline_ref": op.offline_ref,
            "client_created_at": op.client_created_at,
            "sale": op.sale,
        });
        let result = match apply(state, auth, depot_id, op).await {
            Ok(body) => applied(operation_id, &body),
            Err(e) => rejected(operation_id, &e),
        };
        if let Some(err) = result.error.as_ref().filter(|e| !e.retryable) {
            audit_rejection(state, auth, depot_id, trace, err).await?;
        }
        results.push(result);
    }
    Ok(SyncPushResponse { results })
}

async fn audit_rejection(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    mut trace: Value,
    err: &SyncError,
) -> AppResult<()> {
    trace["error_code"] = json!(err.code);
    trace["error_message"] = json!(err.message);
    let entity_id = trace["operation_id"].as_str().map(str::to_owned);
    let mut conn = state.db.acquire().await?;
    audit_repo::insert(
        &mut conn,
        AuditEntry {
            user_id: Some(auth.id()),
            depot_id: Some(depot_id),
            action: "sale.offline_rejected",
            entity_type: "offline_sale",
            entity_id,
            old_values: None,
            new_values: Some(trace),
            reason: None,
            ip_address: None,
        },
    )
    .await?;
    Ok(())
}

fn valid_offline_ref(r: &str) -> bool {
    (1..=40).contains(&r.len()) && r.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

async fn apply(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
    op: SyncOperation,
) -> Result<Value, AppError> {
    if op
        .sale
        .payments
        .iter()
        .any(|p| p.method == PaymentMethod::Credit)
    {
        return Err(AppError::BadRequest(CREDIT_OFFLINE_FORBIDDEN.into()));
    }
    if !valid_offline_ref(&op.offline_ref) {
        return Err(AppError::BadRequest(
            "offline_ref : 1 à 40 caractères [A-Za-z0-9-]".into(),
        ));
    }
    let unit_prices = op.sale.lines.iter().map(|l| l.unit_price).collect();
    // Forme canonique identique à `POST /sales` (même clé → même requête stockée).
    let sale = CreateSale {
        idempotency_key: op.operation_id.to_string(),
        price_type: op.sale.price_type,
        customer_id: op.sale.customer_id,
        lines: op
            .sale
            .lines
            .into_iter()
            .map(|l| CreateSaleLine {
                packaging_id: l.packaging_id,
                quantity: l.quantity,
                discount: l.discount,
            })
            .collect(),
        payments: op.sale.payments,
        notes: op.sale.notes,
        containers_returned: op.sale.containers_returned,
    };
    let meta = OfflineMeta {
        offline_ref: op.offline_ref,
        client_created_at: op.client_created_at,
        unit_prices,
    };
    sale_service::create_inner(state, auth, depot_id, sale, None, Some(&meta))
        .await
        .map(|(_, body)| body)
}

const CREDIT_OFFLINE_FORBIDDEN: &str = "vente à crédit impossible hors ligne";

/// Résultat d'une vente appliquée (ou rejouée), lu dans la réponse stockée de la vente.
fn applied(operation_id: Uuid, body: &Value) -> SyncResult {
    let uuid = |v: &Value| v.as_str().and_then(|s| s.parse::<Uuid>().ok());
    let lines = body["lines"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let shortages: Vec<Shortage> = lines
        .iter()
        .filter_map(|l| {
            let missing_base = l["shortage_base"].as_i64().unwrap_or(0);
            (missing_base > 0).then_some(())?;
            Some(Shortage {
                product_id: uuid(&l["product_id"])?,
                packaging_id: uuid(&l["packaging_id"])?,
                missing_base,
            })
        })
        .collect();
    let price_mismatches = lines
        .iter()
        .filter(|l| l["price_mismatch"].as_bool().unwrap_or(false))
        .filter_map(|l| uuid(&l["packaging_id"]))
        .collect();
    SyncResult {
        operation_id,
        status: if shortages.is_empty() {
            SyncStatus::Applied
        } else {
            SyncStatus::AppliedWithShortage
        },
        sale_id: uuid(&body["id"]),
        number: body["number"].as_str().map(str::to_string),
        shortages,
        price_mismatches,
        error: None,
    }
}

fn rejected(operation_id: Uuid, e: &AppError) -> SyncResult {
    let (code, retryable) = match e {
        AppError::BadRequest(m) if m == CREDIT_OFFLINE_FORBIDDEN => {
            ("CREDIT_OFFLINE_FORBIDDEN", false)
        }
        // Relançable : ouvrir une session de caisse, ou incident serveur passager.
        AppError::CashSessionRequired => (e.code(), true),
        AppError::ServiceUnavailable(_) | AppError::Internal(_) => (e.code(), true),
        AppError::Database(_) => (e.code(), e.code() == "INTERNAL_ERROR"),
        _ => (e.code(), false),
    };
    SyncResult {
        operation_id,
        status: SyncStatus::Rejected,
        sale_id: None,
        number: None,
        shortages: Vec::new(),
        price_mismatches: Vec::new(),
        error: Some(SyncError {
            code: code.to_string(),
            message: e.public_message(),
            retryable,
        }),
    }
}

// ------------------------------- Instantané -------------------------------

fn group_links(links: Vec<ContainerLink>) -> HashMap<Uuid, Vec<SnapshotQty>> {
    let mut by_owner: HashMap<Uuid, Vec<SnapshotQty>> = HashMap::new();
    for l in links {
        by_owner.entry(l.owner_id).or_default().push(SnapshotQty {
            container_id: l.container_id,
            quantity: l.quantity,
        });
    }
    by_owner
}

/// Instantané du dépôt et son empreinte (ETag, hors `generated_at`).
pub async fn snapshot(
    state: &AppState,
    auth: &AuthUser,
    depot_id: Uuid,
) -> AppResult<(SyncSnapshot, String)> {
    auth.ensure_depot_access(state, depot_id).await?;
    let db = &state.db;
    let (code, name) = repo::depot(db, depot_id)
        .await?
        .ok_or_else(|| AppError::NotFound("dépôt introuvable".into()))?;

    let mut compositions = group_links(repo::compositions(db).await?);
    let mut packagings: HashMap<Uuid, Vec<SnapshotPackaging>> = HashMap::new();
    for p in repo::packagings(db).await? {
        packagings
            .entry(p.product_id)
            .or_default()
            .push(SnapshotPackaging {
                containers: compositions.remove(&p.id).unwrap_or_default(),
                id: p.id,
                name: p.name,
                units_per_package: p.units_per_package,
                is_base: p.is_base,
                is_sellable: p.is_sellable,
                price_retail: p.price_retail.map(|d| d.normalize()),
                price_wholesale: p.price_wholesale.map(|d| d.normalize()),
            });
    }
    let products = repo::products(db)
        .await?
        .into_iter()
        .map(|p| SnapshotProduct {
            packagings: packagings.remove(&p.id).unwrap_or_default(),
            id: p.id,
            sku: p.sku,
            name: p.name,
            track_stock: p.track_stock,
        })
        .collect();

    let mut balances: HashMap<Uuid, Vec<SnapshotBalance>> = HashMap::new();
    for b in repo::balances(db, depot_id).await? {
        balances
            .entry(b.product_id)
            .or_default()
            .push(SnapshotBalance {
                packaging_id: b.packaging_id,
                quantity: b.quantity,
            });
    }
    let stock = repo::stock(db, depot_id)
        .await?
        .into_iter()
        .map(|s| SnapshotStock {
            balances: balances.remove(&s.product_id).unwrap_or_default(),
            product_id: s.product_id,
            quantity_base: s.quantity_base,
        })
        .collect();

    let mut held = group_links(repo::customer_containers(db).await?);
    let customers = repo::customers(db)
        .await?
        .into_iter()
        .map(|c| SnapshotCustomer {
            containers: held.remove(&c.id).unwrap_or_default(),
            id: c.id,
            code: c.code,
            name: c.name,
            phone: c.phone,
        })
        .collect();
    let containers = repo::containers(db)
        .await?
        .into_iter()
        .map(|c| SnapshotContainer {
            id: c.id,
            name: c.name,
            deposit_price: c.deposit_price.normalize(),
        })
        .collect();

    let snap = SyncSnapshot {
        generated_at: Utc::now(),
        depot: SnapshotDepot {
            id: depot_id,
            code,
            name,
        },
        user: SnapshotUser {
            id: auth.id(),
            role: auth.role.as_str().to_string(),
        },
        cash_session_id: repo::open_cash_session(db, auth.id(), depot_id).await?,
        products,
        containers,
        stock,
        customers,
    };
    let etag = etag(&snap)?;
    Ok((snap, etag))
}

/// Empreinte SHA-256 du contenu, hors heure de génération.
fn etag(snap: &SyncSnapshot) -> AppResult<String> {
    let mut v = serde_json::to_value(snap)
        .map_err(|e| AppError::Internal(format!("sérialisation instantané : {e}")))?;
    if let Some(m) = v.as_object_mut() {
        m.remove("generated_at");
    }
    let bytes = serde_json::to_vec(&v)
        .map_err(|e| AppError::Internal(format!("sérialisation instantané : {e}")))?;
    let hex: String = Sha256::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    Ok(format!("\"{hex}\""))
}
