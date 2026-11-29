use super::reason::AdjustStockReason;
use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct AdjustStockRequest {
    pub sku: String,
    pub counted_quantity: u32,
    pub reason: AdjustStockReason,
}
