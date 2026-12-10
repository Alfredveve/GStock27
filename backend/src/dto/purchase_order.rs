use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use utoipa::IntoParams;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    dto::{common::money, container::ContainerOpLine, purchase::PaymentIn},
    models::purchase_order::{OrderReceipt, PurchaseOrder, PurchaseOrderLine},
};

/// Commande fournisseur : aucun effet stock / caisse / dette avant réception.
#[derive(Debug, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreatePurchaseOrder {
    pub idempotency_key: String,
    pub supplier_id: Uuid,
    #[serde(default)]
    pub expected_date: Option<NaiveDate>,
    pub notes: Option<String>,
    pub lines: Vec<CreatePurchaseOrderLine>,
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreatePurchaseOrderLine {
    pub packaging_id: Uuid,
    pub quantity: i64,
    /// Coût prévu d'un conditionnement.
    #[serde(deserialize_with = "money::req")]
    pub unit_cost: Decimal,
}

/// Réception (partielle ou totale) : crée un achat normal lié à la commande.
#[derive(Debug, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ReceivePurchaseOrder {
    pub idempotency_key: String,
    pub supplier_reference: Option<String>,
    pub notes: Option<String>,
    pub lines: Vec<ReceiveLine>,
    #[serde(default)]
    pub payments: Vec<PaymentIn>,
    #[serde(default)]
    pub containers_returned: Vec<ContainerOpLine>,
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ReceiveLine {
    pub order_line_id: Uuid,
    /// 1 à reliquat de la ligne.
    pub quantity: i64,
    /// Coût réel d'un conditionnement (fait foi pour le CUMP).
    #[serde(deserialize_with = "money::req")]
    pub unit_cost: Decimal,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ClosePurchaseOrder {
    pub reason: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatusParam {
    /// En cours : `open` ou `partially_received`.
    Pending,
    Open,
    PartiallyReceived,
    Received,
    Closed,
    Cancelled,
}

impl OrderStatusParam {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Open => "open",
            Self::PartiallyReceived => "partially_received",
            Self::Received => "received",
            Self::Closed => "closed",
            Self::Cancelled => "cancelled",
        }
    }
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub struct PurchaseOrderListParams {
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
    pub status: Option<OrderStatusParam>,
    pub supplier_id: Option<Uuid>,
    /// Numéro (sous-chaîne, casse ignorée).
    pub q: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct PurchaseOrderResponse {
    #[serde(flatten)]
    pub order: PurchaseOrder,
    pub lines: Vec<PurchaseOrderLine>,
    pub receipts: Vec<OrderReceipt>,
}
