use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::IntoParams;
use uuid::Uuid;

use crate::models::credit_note::{CreditNote, CreditNoteLine};

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct CreditNoteListParams {
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    pub customer_id: Option<Uuid>,
    /// Numéro d'avoir, de facture ou de retour (sous-chaîne, casse ignorée).
    pub q: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct CreditNoteResponse {
    #[serde(flatten)]
    pub credit_note: CreditNote,
    pub lines: Vec<CreditNoteLine>,
}
