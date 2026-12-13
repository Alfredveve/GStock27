use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

/// Emballage consigné (casier, bouteille consignée…).
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Container {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    /// Valeur de consigne d'une unité.
    pub deposit_price: Decimal,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Ligne de composition : `quantity` emballages contenus dans un conditionnement.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct CompositionItem {
    pub packaging_id: Uuid,
    pub container_id: Uuid,
    pub code: String,
    pub name: String,
    pub quantity: i32,
}

/// Solde d'un emballage (vides au dépôt ou détenus/dus par un tiers), valorisé à la consigne.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct ContainerBalance {
    pub container_id: Uuid,
    pub code: String,
    pub name: String,
    pub quantity: i64,
    pub deposit_price: Decimal,
    /// quantity × deposit_price (exact).
    pub deposit_value: Decimal,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct ContainerMovement {
    pub id: i64,
    pub operation_id: Uuid,
    pub depot_id: Uuid,
    pub container_id: Uuid,
    pub movement_type: String,
    pub empty_delta: i64,
    pub party_delta: i64,
    pub customer_id: Option<Uuid>,
    pub supplier_id: Option<Uuid>,
    pub reference_type: Option<String>,
    pub reference_id: Option<String>,
    pub user_id: Uuid,
    pub reason: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Mouvement + noms joints (emballage, tiers, opérateur) pour le journal.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct ContainerMovementView {
    #[serde(flatten)]
    #[sqlx(flatten)]
    pub movement: ContainerMovement,
    pub container_name: String,
    pub customer_name: Option<String>,
    pub supplier_name: Option<String>,
    pub user_name: String,
    /// Numéro de la vente ou de l'achat lié.
    pub document_number: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ContainerMovementType {
    CustomerOut,
    CustomerReturn,
    SupplierIn,
    SupplierReturn,
    Adjustment,
    /// Vides rendus en échange lors d'une vente anonyme (sans tiers).
    Exchange,
    /// Annulation d'une vente : variations inverses calculées par la vente.
    SaleCancel,
    /// Vides rapportés sans vente par un client anonyme : consigne remboursée en espèces.
    DepositRefund,
    /// Reprise : vides au dépôt (sans tiers) ou solde d'un tiers.
    Opening,
}

impl ContainerMovementType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CustomerOut => "customer_out",
            Self::CustomerReturn => "customer_return",
            Self::SupplierIn => "supplier_in",
            Self::SupplierReturn => "supplier_return",
            Self::Adjustment => "adjustment",
            Self::Exchange => "exchange",
            Self::SaleCancel => "sale_cancel",
            Self::DepositRefund => "deposit_refund",
            Self::Opening => "opening",
        }
    }

    /// (variation des vides du dépôt, variation du solde du tiers) pour `n` > 0.
    /// L'ajustement est signé par l'appelant (`n` peut être négatif).
    pub fn deltas(self, n: i64) -> (i64, i64) {
        match self {
            Self::CustomerOut | Self::SupplierIn => (0, n),
            Self::CustomerReturn => (n, -n),
            Self::SupplierReturn => (-n, -n),
            Self::Adjustment | Self::Exchange | Self::DepositRefund => (n, 0),
            // Fixées par l'import selon le détenteur (vides ou solde tiers).
            Self::Opening => (0, 0),
            // Calculé au cas par cas par l'annulation (voir sale_service::cancel).
            Self::SaleCancel => (0, 0),
        }
    }
}
