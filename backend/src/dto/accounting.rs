use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::models::accounting::{AccountRole, DraftEntry, Journal};

/// Compte du plan comptable. `used` : visé par une affectation ou une écriture figée.
#[derive(Debug, Clone, Serialize, ToSchema, sqlx::FromRow)]
pub struct AccountView {
    pub number: String,
    pub label: String,
    pub is_active: bool,
    pub used: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateAccount {
    /// 2 à 12 chiffres.
    pub number: String,
    pub label: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UpdateAccount {
    pub label: Option<String>,
    pub is_active: Option<bool>,
}

/// Affectation effective d'un rôle (et de sa clé) à un compte.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct MappingView {
    pub role: AccountRole,
    pub key_id: Option<Uuid>,
    /// Code du dépôt, nom du compte de trésorerie ou de la catégorie.
    pub key_label: Option<String>,
    pub account_number: String,
    pub account_label: String,
    /// Vrai si aucune affectation explicite : compte par défaut.
    pub is_default: bool,
}

/// `account_number` absent ou `null` : retour au compte par défaut.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct SetMapping {
    pub role: AccountRole,
    pub key_id: Option<Uuid>,
    pub account_number: Option<String>,
}

/// `period` = `AAAA-MM` (défaut : mois courant) ; filtres facultatifs.
#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct JournalParams {
    #[param(example = "2026-11")]
    pub period: Option<String>,
    #[param(example = "VE")]
    pub journal: Option<Journal>,
    pub depot_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct LineView {
    pub account: String,
    pub account_label: String,
    pub auxiliary: Option<String>,
    pub label: String,
    pub debit: Decimal,
    pub credit: Decimal,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct EntryView {
    pub journal: Journal,
    /// Numéro attribué à la clôture (`null` en brouillard).
    pub number: Option<String>,
    pub date: NaiveDate,
    pub piece: String,
    pub label: String,
    pub source_type: String,
    pub source_id: String,
    pub depot_code: String,
    pub debit_total: Decimal,
    pub credit_total: Decimal,
    pub lines: Vec<LineView>,
}

/// Journal d'un mois : `provisional` = brouillard calculé (mois non clos).
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct JournalView {
    pub period: String,
    pub provisional: bool,
    pub currency_label: String,
    pub entries: Vec<EntryView>,
}

impl From<DraftEntry> for EntryView {
    fn from(e: DraftEntry) -> Self {
        let debit_total = e.lines.iter().map(|l| l.debit).sum();
        let credit_total = e.lines.iter().map(|l| l.credit).sum();
        EntryView {
            journal: e.journal,
            number: None,
            date: e.date,
            piece: e.piece,
            label: e.label,
            source_type: e.source_type,
            source_id: e.source_id,
            depot_code: e.depot_code,
            debit_total,
            credit_total,
            lines: e
                .lines
                .into_iter()
                .map(|l| LineView {
                    account: l.account,
                    account_label: l.account_label,
                    auxiliary: l.auxiliary,
                    label: l.label,
                    debit: l.debit,
                    credit: l.credit,
                })
                .collect(),
        }
    }
}

/// Période comptable mensuelle (`status` = `open` | `closed`).
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PeriodView {
    /// `AAAA-MM`.
    pub period: String,
    pub status: String,
    pub closed_at: Option<DateTime<Utc>>,
    pub closed_by_name: Option<String>,
    /// Nombre d'écritures figées (`null` si ouverte).
    pub entry_count: Option<i32>,
}
