use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::dto::report::ExportFormatParam;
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
    /// Seule période clôturable maintenant : plus ancien mois ouvert, terminé dans le fuseau
    /// métier depuis 10 min, avec de l'activité.
    pub closable: bool,
}

/// `account` requis ; périodes `AAAA-MM` (défaut : mois courant).
#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct LedgerParams {
    #[param(example = "411")]
    pub account: Option<String>,
    pub auxiliary: Option<String>,
    #[param(example = "2026-11")]
    pub from_period: Option<String>,
    #[param(example = "2026-11")]
    pub to_period: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct LedgerLineView {
    pub date: NaiveDate,
    pub journal: Journal,
    pub number: Option<String>,
    pub piece: String,
    pub label: String,
    pub auxiliary: Option<String>,
    pub debit: Decimal,
    pub credit: Decimal,
    /// Solde cumulé (débit − crédit) après la ligne.
    pub balance: Decimal,
}

/// Grand livre d'un compte (et éventuellement d'un auxiliaire) sur une plage de mois.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct LedgerView {
    pub account: String,
    pub account_label: String,
    pub auxiliary: Option<String>,
    /// Solde (débit − crédit) avant la première période.
    pub opening: Decimal,
    pub lines: Vec<LedgerLineView>,
    pub debit_total: Decimal,
    pub credit_total: Decimal,
    pub closing: Decimal,
    /// Vrai si un mois de la plage n'est pas clos (écritures provisoires).
    pub provisional: bool,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct BalanceParams {
    #[param(example = "2026-11")]
    pub from_period: Option<String>,
    #[param(example = "2026-11")]
    pub to_period: Option<String>,
    /// Une ligne par auxiliaire (clients, fournisseurs) au lieu d'une par compte.
    pub auxiliaries: Option<bool>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct BalanceRow {
    pub account: String,
    pub account_label: String,
    pub auxiliary: Option<String>,
    pub opening: Decimal,
    pub debit: Decimal,
    pub credit: Decimal,
    pub closing: Decimal,
}

#[derive(Debug, Clone, Default, Serialize, ToSchema)]
pub struct BalanceTotals {
    pub opening: Decimal,
    pub debit: Decimal,
    pub credit: Decimal,
    pub closing: Decimal,
}

/// Balance générale : soldes d'ouverture, mouvements de la plage et soldes de clôture.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct BalanceView {
    pub rows: Vec<BalanceRow>,
    pub totals: BalanceTotals,
    /// Vrai si un mois de la plage n'est pas clos (écritures provisoires).
    pub provisional: bool,
}

/// `period` = `AAAA-MM` (défaut : mois courant).
#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct ChecksParams {
    #[param(example = "2026-11")]
    pub period: Option<String>,
}

/// Excédent de caisse déclaré à la clôture (jamais comptabilisé).
#[derive(Debug, Clone, Serialize, ToSchema, sqlx::FromRow)]
pub struct CashSurplusView {
    pub cash_session_id: Uuid,
    pub depot_code: String,
    pub user_name: String,
    pub closed_at: DateTime<Utc>,
    pub difference: Decimal,
    pub closing_note: Option<String>,
}

/// Vente hors ligne ayant rendu un stock négatif (manque à régulariser).
#[derive(Debug, Clone, Serialize, ToSchema, sqlx::FromRow)]
pub struct OfflineShortageView {
    pub sale_id: Uuid,
    pub sale_number: String,
    pub offline_ref: Option<String>,
    pub product_name: String,
    pub shortage_base: i64,
}

/// Tiers dont le solde comptable (auxiliaire 411 / 401, toutes périodes à ce jour) diffère du
/// solde métier : code renommé ou réutilisé après une clôture, données antérieures… `kind` =
/// `customer` | `supplier` ; `name` / `operational_balance` nuls si aucun tiers ne porte le code.
/// Soldes au sens du tiers : dû par le client, dû au fournisseur.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PartyMismatchView {
    pub kind: String,
    pub code: String,
    pub name: Option<String>,
    pub operational_balance: Option<Decimal>,
    pub accounting_balance: Decimal,
}

/// Solde métier d'un client ou fournisseur (lecture).
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct PartyBalance {
    pub kind: String,
    pub code: String,
    pub name: String,
    pub balance: Decimal,
}

/// Points à vérifier d'un mois avant clôture.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ChecksView {
    pub period: String,
    pub cash_surpluses: Vec<CashSurplusView>,
    /// Écritures mouvementant le compte d'attente.
    pub suspense_entries: Vec<EntryView>,
    pub offline_shortages: Vec<OfflineShortageView>,
    /// Concordance tiers, à la date du jour (indépendante de `period`).
    pub party_mismatches: Vec<PartyMismatchView>,
    /// Solde (débit − crédit) du compte de reprise des soldes d'ouverture cumulé jusqu'à la fin
    /// de la période : à solder par le comptable tant qu'il n'est pas nul.
    pub opening_balance: Decimal,
    /// Concordance stock / compta : le compte de stock doit égaler la somme des mouvements de
    /// stock jusqu'à la fin de la période, et les soldes de stock actuels doivent égaler la
    /// somme de tous les mouvements.
    pub stock_reconciliation: StockReconciliationView,
}

/// Résultat du contrôle stock / compta (tous les montants sont en valeur, débit − crédit).
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct StockReconciliationView {
    /// Solde du compte de stock (débit − crédit) cumulé jusqu'à la fin de la période.
    pub accounting_balance: Decimal,
    /// Σ `value_delta` des mouvements de stock créés jusqu'à la fin de la période.
    pub movements_value: Decimal,
    /// Σ `stock_value` des soldes de stock actuels.
    pub stock_value: Decimal,
    /// Σ `value_delta` de tous les mouvements de stock, à ce jour.
    pub movements_total: Decimal,
    /// `true` si les deux écarts sont nuls.
    pub balanced: bool,
}

/// Format d'export du journal.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum JournalExportFormat {
    Csv,
    Xlsx,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct JournalExportParams {
    #[param(example = "csv")]
    pub format: JournalExportFormat,
    #[param(example = "2026-11")]
    pub period: Option<String>,
    #[param(example = "VE")]
    pub journal: Option<Journal>,
    pub depot_id: Option<Uuid>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct LedgerExportParams {
    #[param(example = "xlsx")]
    pub format: ExportFormatParam,
    #[param(example = "411")]
    pub account: Option<String>,
    pub auxiliary: Option<String>,
    #[param(example = "2026-11")]
    pub from_period: Option<String>,
    #[param(example = "2026-11")]
    pub to_period: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct BalanceExportParams {
    #[param(example = "xlsx")]
    pub format: ExportFormatParam,
    #[param(example = "2026-11")]
    pub from_period: Option<String>,
    #[param(example = "2026-11")]
    pub to_period: Option<String>,
    pub auxiliaries: Option<bool>,
}
