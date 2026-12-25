use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PriceType {
    Retail,
    Wholesale,
    /// Vente mixte : chaque ligne au prix de son conditionnement (détail pour l'unité de base,
    /// gros pour les autres). Porté par la vente, jamais par une ligne.
    Mixed,
}

impl PriceType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Retail => "retail",
            Self::Wholesale => "wholesale",
            Self::Mixed => "mixed",
        }
    }

    /// Type de prix effectivement appliqué à une ligne de conditionnement `is_base`.
    pub fn for_line(self, is_base: bool) -> PriceType {
        match self {
            Self::Mixed if is_base => Self::Retail,
            Self::Mixed => Self::Wholesale,
            other => other,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PaymentMethod {
    Cash,
    MobileMoney,
    Card,
    BankTransfer,
    /// Vente à crédit : porte le montant au compte client (pas un encaissement).
    Credit,
}

impl PaymentMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Cash => "cash",
            Self::MobileMoney => "mobile_money",
            Self::Card => "card",
            Self::BankTransfer => "bank_transfer",
            Self::Credit => "credit",
        }
    }
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Sale {
    pub id: Uuid,
    pub depot_id: Uuid,
    pub number: String,
    pub seller_id: Uuid,
    pub price_type: String,
    pub status: String,
    pub subtotal: Decimal,
    pub discount_total: Decimal,
    pub total: Decimal,
    pub paid_total: Decimal,
    pub change_due: Decimal,
    pub cost_total: Decimal,
    pub stock_operation_id: Option<Uuid>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub cancelled_at: Option<DateTime<Utc>>,
    pub cancelled_by: Option<Uuid>,
    pub cancel_reason: Option<String>,
    pub cash_session_id: Option<Uuid>,
    pub customer_id: Option<Uuid>,
    /// Client de passage (fiche créée par téléphone) : pas de grand livre ni de solde de vides.
    pub walk_in: bool,
    /// Consigne d'emballages facturée (vente anonyme), hors total et hors marge.
    pub deposit_total: Decimal,
    /// Vente encaissée hors ligne puis synchronisée.
    pub is_offline: bool,
    /// Référence du ticket provisoire imprimé hors ligne (`HL-…`).
    pub offline_ref: Option<String>,
    /// Heure de la vente sur l'appareil (informative ; la date comptable est `created_at`).
    pub client_created_at: Option<DateTime<Utc>>,
}

/// Emballages d'une vente : partis, rendus en échange, facturés en consigne.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct SaleContainer {
    pub sale_id: Uuid,
    pub container_id: Uuid,
    pub quantity_out: i64,
    pub quantity_returned: i64,
    pub deposit_quantity: i64,
    pub deposit_price: Decimal,
    pub deposit_amount: Decimal,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct SaleLine {
    pub id: Uuid,
    pub sale_id: Uuid,
    pub line_no: i32,
    pub product_id: Uuid,
    pub packaging_id: Uuid,
    pub quantity: i64,
    pub quantity_base: i64,
    pub unit_price: Decimal,
    pub discount: Decimal,
    pub line_total: Decimal,
    pub cost_amount: Decimal,
    /// Quantité déjà retournée (retours partiels).
    pub returned_quantity: i64,
    /// Unités de base vendues sans stock (vente hors ligne, à régulariser).
    pub shortage_base: i64,
    /// Prix hors ligne accepté mais différent du prix catalogue à la synchronisation.
    pub price_mismatch: bool,
    pub product_name: String,
    pub packaging_name: String,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct SalePayment {
    pub id: Uuid,
    pub sale_id: Uuid,
    pub method: String,
    pub amount: Decimal,
    pub reference: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Ligne d'historique : vente + noms (vendeur, client), sans coût ni marge.
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct SaleSummary {
    pub id: Uuid,
    pub number: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub seller_id: Uuid,
    pub seller_name: String,
    pub customer_id: Option<Uuid>,
    pub customer_name: Option<String>,
    pub subtotal: Decimal,
    pub discount_total: Decimal,
    pub total: Decimal,
    pub deposit_total: Decimal,
    pub paid_total: Decimal,
    pub change_due: Decimal,
    pub cancelled_at: Option<DateTime<Utc>>,
    /// Référence du ticket provisoire d'une vente hors ligne.
    pub offline_ref: Option<String>,
    /// Client de passage (fiche par téléphone).
    pub walk_in: bool,
}

/// Noms affichés d'une vente (détail).
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct SaleNames {
    pub seller_name: String,
    pub customer_name: Option<String>,
    pub cancelled_by_name: Option<String>,
    pub invoice_id: Option<Uuid>,
    pub invoice_number: Option<String>,
}
