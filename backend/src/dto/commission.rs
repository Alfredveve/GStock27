use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::IntoParams;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{dto::common::money, models::commission::CommissionPayout};

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct SetCommissionRate {
    /// Pourcentage de la marge, 0 à 100, 4 décimales max.
    #[serde(deserialize_with = "money::req")]
    pub rate: Decimal,
    /// Défaut : aujourd'hui (fuseau métier). Au plus tôt le 1er du mois courant.
    #[serde(default)]
    pub effective_from: Option<NaiveDate>,
}

/// `month` = `YYYY-MM`.
#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct MonthParams {
    pub month: String,
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PayCommission {
    pub idempotency_key: String,
    pub month: String,
    /// Montant affiché à l'opérateur (garde-fou : 409 si le calcul a changé).
    #[serde(deserialize_with = "money::req")]
    pub expected_amount: Decimal,
    pub notes: Option<String>,
}

/// Ligne de relevé mensuel d'un vendeur pour un dépôt.
#[derive(Debug, Clone, Serialize)]
pub struct CommissionRow {
    pub seller_id: Uuid,
    pub seller_name: String,
    /// Taux actuel (%), à titre indicatif.
    pub current_rate: Decimal,
    /// Marge nette du mois (ventes − annulations − retours).
    pub margin: Decimal,
    /// Commission exacte du mois (peut être négative).
    pub commission: Decimal,
    /// Solde dû au vendeur à la fin du mois (avant le versement de ce mois).
    pub due: Decimal,
    /// Montant versable = partie entière du solde dû (si > 0).
    pub amount_payable: Decimal,
    /// Mois terminé, sans versement, montant versable > 0.
    pub payable: bool,
    /// Mois antérieur au dernier mois versé (son solde est inclus dans ce versement).
    pub superseded: bool,
    pub payout: Option<CommissionPayout>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CommissionEventView {
    pub kind: String,
    pub at: DateTime<Utc>,
    pub sale_id: Uuid,
    pub sale_number: String,
    pub document_number: String,
    pub margin: Decimal,
    pub rate: Decimal,
    pub commission: Decimal,
}

#[derive(Debug, Clone, Serialize)]
pub struct CommissionStatement {
    pub depot_id: Uuid,
    pub month: String,
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
    #[serde(flatten)]
    pub row: CommissionRow,
    pub events: Vec<CommissionEventView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CommissionList {
    pub depot_id: Uuid,
    pub month: String,
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
    pub items: Vec<CommissionRow>,
}
