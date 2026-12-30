use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use utoipa::IntoParams;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    dto::{
        container::ContainerOpLine,
        sale::{CreatePayment, CreateSaleLine},
    },
    models::{
        quote::{Quote, QuoteLine},
        sale::PriceType,
    },
};

/// Devis : prix catalogue au type choisi, figés à l'émission ; remises Admin/Superuser.
#[derive(Debug, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateQuote {
    pub idempotency_key: String,
    #[serde(default = "default_price_type")]
    pub price_type: PriceType,
    #[serde(default)]
    pub customer_id: Option<Uuid>,
    /// Dernier jour de validité (inclus), entre aujourd'hui et +366 jours.
    pub valid_until: NaiveDate,
    pub lines: Vec<CreateSaleLine>,
    pub notes: Option<String>,
}

fn default_price_type() -> PriceType {
    PriceType::Retail
}

/// Transformation en vente aux prix du devis : paiements et vides rendus comme au POS.
#[derive(Debug, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ConvertQuote {
    pub idempotency_key: String,
    /// Client si le devis n'en a pas (sinon absent ou identique).
    #[serde(default)]
    pub customer_id: Option<Uuid>,
    pub payments: Vec<CreatePayment>,
    #[serde(default)]
    pub containers_returned: Vec<ContainerOpLine>,
    pub notes: Option<String>,
    /// Motif de dérogation à la vente à perte (Admin uniquement, audité `sale.loss_override`).
    #[serde(default)]
    pub loss_override_reason: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CancelQuote {
    pub reason: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum QuoteStatusParam {
    Open,
    Converted,
    Cancelled,
    /// Ouverts dont la validité est dépassée.
    Expired,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct QuoteListParams {
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    pub status: Option<QuoteStatusParam>,
    pub customer_id: Option<Uuid>,
    /// Numéro (sous-chaîne, casse ignorée).
    pub q: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct QuoteResponse {
    #[serde(flatten)]
    pub quote: Quote,
    pub lines: Vec<QuoteLine>,
}
