use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::dto::common::{DEFAULT_LIMIT, MAX_LIMIT};

/// Type de données importé (un fichier = un type).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ImportKind {
    Products,
    Customers,
    Suppliers,
    Stock,
    Containers,
}

impl ImportKind {
    pub const ALL: [ImportKind; 5] = [
        Self::Products,
        Self::Customers,
        Self::Suppliers,
        Self::Stock,
        Self::Containers,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Products => "products",
            Self::Customers => "customers",
            Self::Suppliers => "suppliers",
            Self::Stock => "stock",
            Self::Containers => "containers",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.as_str() == s)
    }

    /// Action d'audit et portée d'idempotence (`import.<kind>`).
    pub fn action(self) -> &'static str {
        match self {
            Self::Products => "import.products",
            Self::Customers => "import.customers",
            Self::Suppliers => "import.suppliers",
            Self::Stock => "import.stock",
            Self::Containers => "import.containers",
        }
    }

    /// Le type porte sur un dépôt (solde tiers, stock, emballages).
    pub fn needs_depot(self) -> bool {
        !matches!(self, Self::Products)
    }
}

/// `check` : contrôle à blanc (rien n'est enregistré) ; `apply` : application tout-ou-rien.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ImportMode {
    Check,
    Apply,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct ImportParams {
    pub mode: ImportMode,
    /// Requis pour clients, fournisseurs, stock et emballages.
    pub depot_id: Option<Uuid>,
    /// Requis en mode `apply` (8 à 100 caractères).
    pub idempotency_key: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum TemplateFormat {
    Xlsx,
    Csv,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct TemplateParams {
    pub format: TemplateFormat,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct ImportListParams {
    pub kind: Option<ImportKind>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

impl ImportListParams {
    pub fn limit(&self) -> i64 {
        self.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT)
    }

    pub fn offset(&self) -> i64 {
        self.offset.unwrap_or(0).max(0)
    }
}

/// Erreur d'une ligne du fichier importé (`line` = numéro de ligne du fichier, 1 = en-têtes ;
/// 0 = erreur portant sur le fichier entier).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
pub struct RowError {
    pub line: u32,
    /// Libellé de la colonne concernée, si l'erreur porte sur une cellule.
    pub column: Option<String>,
    pub code: String,
    pub message: String,
}

impl RowError {
    pub fn new(line: u32, column: Option<&str>, code: &str, message: impl Into<String>) -> Self {
        Self {
            line,
            column: column.map(str::to_owned),
            code: code.to_owned(),
            message: message.into(),
        }
    }
}

/// Récapitulatif : créations / mises à jour, totaux repris (montants en chaîne).
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize, ToSchema)]
pub struct ImportSummary {
    pub created: u32,
    pub updated: u32,
    pub stock_value: Option<Decimal>,
    pub customer_balance: Option<Decimal>,
    pub supplier_balance: Option<Decimal>,
    pub container_quantity: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
pub struct ImportReport {
    pub kind: ImportKind,
    pub mode: ImportMode,
    /// Lignes de données lues.
    pub rows: u32,
    pub valid: bool,
    pub errors: Vec<RowError>,
    pub summary: ImportSummary,
    /// Empreinte SHA-256 du fichier (hexadécimal).
    pub file_hash: String,
    /// Reprise enregistrée (`apply` réussi uniquement).
    pub import_id: Option<Uuid>,
}

/// Reprise enregistrée (historique).
#[derive(Debug, Clone, Serialize, ToSchema, sqlx::FromRow)]
pub struct DataImportView {
    pub id: Uuid,
    pub kind: String,
    pub depot_id: Option<Uuid>,
    pub depot_code: Option<String>,
    pub user_id: Uuid,
    pub user_name: String,
    pub file_hash: String,
    pub row_count: i32,
    pub summary: serde_json::Value,
    pub created_at: DateTime<Utc>,
}
