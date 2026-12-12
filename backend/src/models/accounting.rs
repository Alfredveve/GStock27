use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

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
}

impl AccountRole {
    pub const ALL: [AccountRole; 18] = [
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
        }
    }
}
