use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::models::sale_return::{SaleReturn, SaleReturnLine};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RefundMethod {
    /// Espèces sorties de la caisse de l'opérateur.
    Cash,
    /// Au compte du client de la vente (réduit sa dette ou crée un avoir).
    Credit,
    /// Mobile money, carte, virement : remboursé hors caisse, simplement enregistré.
    Other,
}

impl RefundMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Cash => "cash",
            Self::Credit => "credit",
            Self::Other => "other",
        }
    }
}

/// Retour partiel d'une vente. Idempotent.
#[derive(Debug, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateSaleReturn {
    pub idempotency_key: String,
    pub reason: String,
    pub refund_method: RefundMethod,
    pub lines: Vec<ReturnLineIn>,
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ReturnLineIn {
    pub sale_line_id: Uuid,
    pub quantity: i64,
    /// `false` : article défectueux, non remis en stock (perte au coût d'origine).
    #[serde(default = "yes")]
    pub restock: bool,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Serialize)]
pub struct SaleReturnResponse {
    #[serde(flatten)]
    pub header: SaleReturn,
    pub lines: Vec<SaleReturnLine>,
}
