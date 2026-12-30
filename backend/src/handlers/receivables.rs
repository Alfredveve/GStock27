use axum::{
    Json,
    extract::{Path, State},
};
use uuid::Uuid;

use crate::{
    dto::{
        common::Page,
        receivable::{OverdueParams, PaymentTermRequest, PaymentTermView},
    },
    errors::AppResult,
    extract::{AppJson, AppQuery},
    middleware::auth::AuthUser,
    models::receivable::OverdueCustomer,
    services::receivable_service as svc,
    state::AppState,
};

/// GET /api/v1/customers/{customer_id}/payment-term — délai de paiement (Admin, Superuser).
#[utoipa::path(
    get, path = "/customers/{customer_id}/payment-term", tag = "receivables",
    params(("customer_id" = Uuid, Path)),
    responses((status = 200, description = "Délai de paiement (null = aucun)"),
              (status = 403, description = "Réservé à l'Admin et au Superuser"),
              (status = 404, description = "Client introuvable"))
)]
pub async fn get_payment_term(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(customer_id): Path<Uuid>,
) -> AppResult<Json<PaymentTermView>> {
    svc::payment_term(&state, &auth, customer_id)
        .await
        .map(Json)
}

/// PUT /api/v1/customers/{customer_id}/payment-term — délai de paiement (Admin, Superuser).
#[utoipa::path(
    put, path = "/customers/{customer_id}/payment-term", tag = "receivables",
    params(("customer_id" = Uuid, Path)), request_body = PaymentTermRequest,
    responses((status = 200, description = "Délai enregistré"),
              (status = 400, description = "Délai hors 0 à 3650 jours"),
              (status = 403, description = "Réservé à l'Admin et au Superuser"),
              (status = 404, description = "Client introuvable"))
)]
pub async fn put_payment_term(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(customer_id): Path<Uuid>,
    AppJson(req): AppJson<PaymentTermRequest>,
) -> AppResult<Json<PaymentTermView>> {
    svc::set_payment_term(&state, &auth, customer_id, req)
        .await
        .map(Json)
}

/// GET /api/v1/receivables/overdue?limit&offset — clients en retard (Admin, Superuser).
#[utoipa::path(
    get, path = "/receivables/overdue", tag = "receivables", params(OverdueParams),
    responses((status = 200, description = "Clients en retard, du plus gros montant échu au plus petit"),
              (status = 403, description = "Réservé à l'Admin et au Superuser"))
)]
pub async fn overdue(
    State(state): State<AppState>,
    auth: AuthUser,
    AppQuery(p): AppQuery<OverdueParams>,
) -> AppResult<Json<Page<OverdueCustomer>>> {
    svc::overdue(&state, &auth, p).await.map(Json)
}
