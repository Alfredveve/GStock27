use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

/// Rôle comptable : une affectation rôle (+ clé) → numéro de compte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AccountRole {
    SalesGoods,
    SalesServices,
    Purchases,
    StockVariation,
    Stock,
    Customers,
    Suppliers,
    ContainerDeposits,
    MobileMoney,
    Card,
    BankTransfer,
    OtherRefunds,
    CashShortage,
    Commissions,
    Suspense,
    /// Clé = dépôt.
    CashRegister,
    /// Clé = compte de trésorerie (coffre ou banque).
    Treasury,
    /// Clé = catégorie de dépense.
    ExpenseCategory,
    /// Contrepartie des soldes repris (journal `AN`).
    OpeningBalance,
}

impl AccountRole {
    pub const ALL: [AccountRole; 19] = [
        Self::SalesGoods,
        Self::SalesServices,
        Self::Purchases,
        Self::StockVariation,
        Self::Stock,
        Self::Customers,
        Self::Suppliers,
        Self::ContainerDeposits,
        Self::MobileMoney,
        Self::Card,
        Self::BankTransfer,
        Self::OtherRefunds,
        Self::CashShortage,
        Self::Commissions,
        Self::Suspense,
        Self::CashRegister,
        Self::Treasury,
        Self::ExpenseCategory,
        Self::OpeningBalance,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::SalesGoods => "sales_goods",
            Self::SalesServices => "sales_services",
            Self::Purchases => "purchases",
            Self::StockVariation => "stock_variation",
            Self::Stock => "stock",
            Self::Customers => "customers",
            Self::Suppliers => "suppliers",
            Self::ContainerDeposits => "container_deposits",
            Self::MobileMoney => "mobile_money",
            Self::Card => "card",
            Self::BankTransfer => "bank_transfer",
            Self::OtherRefunds => "other_refunds",
            Self::CashShortage => "cash_shortage",
            Self::Commissions => "commissions",
            Self::Suspense => "suspense",
            Self::CashRegister => "cash_register",
            Self::Treasury => "treasury",
            Self::ExpenseCategory => "expense_category",
            Self::OpeningBalance => "opening_balance",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.as_str() == s)
    }

    /// Rôle portant une clé (dépôt, compte de trésorerie, catégorie).
    pub fn is_keyed(self) -> bool {
        matches!(
            self,
            Self::CashRegister | Self::Treasury | Self::ExpenseCategory
        )
    }

    /// Compte par défaut d'un rôle sans clé (`None` pour les rôles à clé).
    pub fn default_number(self) -> Option<&'static str> {
        Some(match self {
            Self::SalesGoods => "701",
            Self::SalesServices => "706",
            Self::Purchases => "601",
            Self::StockVariation => "6031",
            Self::Stock => "31",
            Self::Customers => "411",
            Self::Suppliers => "401",
            Self::ContainerDeposits => "4194",
            Self::MobileMoney => "5851",
            Self::Card => "5852",
            Self::BankTransfer => "5853",
            Self::OtherRefunds => "4718",
            Self::CashShortage => "6588",
            Self::Commissions => "6612",
            Self::Suspense => "471",
            Self::OpeningBalance => "4719",
            Self::CashRegister | Self::Treasury | Self::ExpenseCategory => return None,
        })
    }

    /// Intitulé repris quand le compte par défaut n'est plus dans le plan (rôles sans clé).
    pub fn default_label(self) -> &'static str {
        match self {
            Self::SalesGoods => "Ventes de marchandises",
            Self::SalesServices => "Services vendus",
            Self::Purchases => "Achats de marchandises",
            Self::StockVariation => "Variations des stocks de marchandises",
            Self::Stock => "Marchandises",
            Self::Customers => "Clients",
            Self::Suppliers => "Fournisseurs, dettes en compte",
            Self::ContainerDeposits => "Clients, dettes pour emballages et matériels consignés",
            Self::MobileMoney => "Virements de fonds, mobile money",
            Self::Card => "Virements de fonds, carte bancaire",
            Self::BankTransfer => "Virements de fonds, virement bancaire",
            Self::OtherRefunds => "Comptes d'attente, remboursements hors caisse",
            Self::CashShortage => "Autres charges diverses, manquants de caisse",
            Self::Commissions => "Commissions",
            Self::Suspense => "Comptes d'attente",
            Self::CashRegister => "Caisse",
            Self::Treasury => "Trésorerie",
            Self::ExpenseCategory => "Charges diverses",
            Self::OpeningBalance => "Reprise des soldes d'ouverture",
        }
    }
}

/// Tiers dont le code sert d'auxiliaire (411 / 401).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartyKind {
    Customer,
    Supplier,
}

/// Journal comptable.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize, ToSchema,
)]
pub enum Journal {
    /// À-nouveaux de reprise : premier dans l'ordre (avant VE à horodatage égal).
    #[serde(rename = "AN")]
    An,
    #[serde(rename = "VE")]
    Ve,
    #[serde(rename = "AC")]
    Ac,
    #[serde(rename = "CA")]
    Ca,
    #[serde(rename = "BQ")]
    Bq,
    #[serde(rename = "OD")]
    Od,
}

impl Journal {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::An => "AN",
            Self::Ve => "VE",
            Self::Ac => "AC",
            Self::Ca => "CA",
            Self::Bq => "BQ",
            Self::Od => "OD",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        [Self::An, Self::Ve, Self::Ac, Self::Ca, Self::Bq, Self::Od]
            .into_iter()
            .find(|j| j.as_str() == s)
    }
}

/// Ligne d'écriture du brouillard : exactement un montant > 0.
#[derive(Debug, Clone)]
pub struct DraftLine {
    pub account: String,
    pub account_label: String,
    pub auxiliary: Option<String>,
    pub label: String,
    pub debit: Decimal,
    pub credit: Decimal,
}

/// Écriture du brouillard (non numérotée), équilibrée, ≥ 2 lignes.
#[derive(Debug, Clone)]
pub struct DraftEntry {
    pub journal: Journal,
    pub at: DateTime<Utc>,
    /// Date locale (fuseau métier).
    pub date: NaiveDate,
    pub depot_id: Uuid,
    pub depot_code: String,
    pub piece: String,
    pub label: String,
    pub source_type: String,
    pub source_id: String,
    pub lines: Vec<DraftLine>,
}

/// Vente lue pour le brouillard (créée ou annulée dans le mois).
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct SaleSource {
    pub id: Uuid,
    pub depot_id: Uuid,
    pub number: String,
    pub invoice_number: Option<String>,
    pub customer_code: Option<String>,
    pub created_at: DateTime<Utc>,
    pub created_date: NaiveDate,
    pub cancelled_at: Option<DateTime<Utc>>,
    pub cancelled_date: Option<NaiveDate>,
    pub is_offline: bool,
    /// `client_created_at` local, « AAAA-MM-JJ HH:MM ».
    pub offline_at: Option<String>,
    pub total: Decimal,
    pub deposit_total: Decimal,
    pub change_due: Decimal,
    pub goods_total: Decimal,
    pub services_total: Decimal,
    pub cash_total: Decimal,
    pub mobile_total: Decimal,
    pub card_total: Decimal,
    pub bank_total: Decimal,
}

/// Retour de vente lu pour le brouillard.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ReturnSource {
    pub id: Uuid,
    pub depot_id: Uuid,
    pub number: String,
    pub credit_note_number: Option<String>,
    pub customer_code: Option<String>,
    pub created_at: DateTime<Utc>,
    pub created_date: NaiveDate,
    pub refund_method: String,
    pub refund_total: Decimal,
    pub goods_refund: Decimal,
    pub services_refund: Decimal,
}

/// Achat lu pour le brouillard.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct PurchaseSource {
    pub id: Uuid,
    pub depot_id: Uuid,
    pub number: String,
    pub supplier_code: String,
    pub supplier_reference: Option<String>,
    pub created_at: DateTime<Utc>,
    pub created_date: NaiveDate,
    pub total: Decimal,
}

/// Mouvement de trésorerie simple lu pour le brouillard (règlement fournisseur ou client,
/// remboursement de consigne, versement de commission). `amount` > 0.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct FlowSource {
    pub id: String,
    pub depot_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub created_date: NaiveDate,
    /// Code du tiers (fournisseur / client), si la source en a un.
    pub party_code: Option<String>,
    /// Moyen de paiement (`cash`, `mobile_money`, `card`, `bank_transfer`).
    pub method: String,
    pub amount: Decimal,
    pub piece: String,
    /// Référence complémentaire pour le libellé.
    pub reference: Option<String>,
}

/// Mouvement de trésorerie lu pour le brouillard (hors dépenses). `amount` signé (+ entrée).
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct TreasurySource {
    pub id: i64,
    pub account_id: Uuid,
    /// `safe` ou `bank`.
    pub kind: String,
    /// Dépôt du coffre (`None` pour une banque).
    pub depot_id: Option<Uuid>,
    pub movement_type: String,
    pub amount: Decimal,
    pub reference_type: Option<String>,
    pub reference_id: Option<String>,
    pub transfer_id: Option<Uuid>,
    pub reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub created_date: NaiveDate,
}

/// Session de caisse close avec un manquant (`difference` < 0).
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ShortageSource {
    pub id: Uuid,
    pub depot_id: Uuid,
    pub closed_at: DateTime<Utc>,
    pub closed_date: NaiveDate,
    pub difference: Decimal,
}

/// Dépense créée ou annulée dans le mois.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ExpenseSource {
    pub id: Uuid,
    pub depot_id: Uuid,
    pub number: String,
    pub account_id: Uuid,
    /// Nature du compte payeur (`safe` / `bank`).
    pub account_kind: String,
    pub category_id: Uuid,
    pub category_name: String,
    pub payee: String,
    pub reason: String,
    pub amount: Decimal,
    pub created_at: DateTime<Utc>,
    pub created_date: NaiveDate,
    pub cancelled_at: Option<DateTime<Utc>>,
    pub cancelled_date: Option<NaiveDate>,
}

/// Période close (lue avec le nom de l'auteur de la clôture).
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ClosedPeriod {
    pub period: NaiveDate,
    pub closed_at: DateTime<Utc>,
    pub closed_by_name: Option<String>,
    pub entry_count: i32,
}

/// Écriture figée.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct FrozenEntry {
    pub id: Uuid,
    pub journal: String,
    pub number: String,
    pub entry_date: NaiveDate,
    pub depot_id: Uuid,
    pub depot_code: String,
    pub piece: String,
    pub label: String,
    pub source_type: String,
    pub source_id: String,
}

/// Ligne d'écriture figée.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct FrozenLine {
    pub entry_id: Uuid,
    pub account_number: String,
    pub account_label: String,
    pub auxiliary: Option<String>,
    pub label: String,
    pub debit: Decimal,
    pub credit: Decimal,
}
