//! Caisse hors ligne : application des ventes envoyées par lots (`sync/push`).
//! Chaque opération passe par `sale_service::create_inner` en mode hors ligne, dans sa propre
//! transaction : une vente rejetée ne bloque pas les suivantes.
use serde_json::Value;
use uuid::Uuid;

use crate::{
    dto::{
        sale::{CreateSale, CreateSaleLine},
        sync::{
            Shortage, SyncError, SyncOperation, SyncPush, SyncPushResponse, SyncResult, SyncStatus,
        },
    },
    errors::{AppError, AppResult},
    middleware::auth::AuthUser,
    models::sale::PaymentMethod,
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
        let result = match apply(state, auth, depot_id, op).await {
            Ok(body) => applied(operation_id, &body),
            Err(e) => rejected(operation_id, &e),
        };
        results.push(result);
    }
    Ok(SyncPushResponse { results })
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
