use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

/// Délai de paiement d'un client, en jours (0 à 3650). `null` = pas de suivi d'échéance.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PaymentTermRequest {
    pub payment_term_days: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct PaymentTermView {
    pub customer_id: Uuid,
    pub payment_term_days: Option<i64>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct OverdueParams {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}
