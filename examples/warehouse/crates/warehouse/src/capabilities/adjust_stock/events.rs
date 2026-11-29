use serde::{Deserialize, Serialize};

pub(super) const GOODS_RECEIVED: &str = "GoodsReceived";
pub(super) const GOODS_ISSUED: &str = "GoodsIssued";
pub(super) const STOCK_ADJUSTED: &str = "StockAdjusted";

#[derive(Deserialize)]
pub(super) struct GoodsReceived {
    pub sku: String,
    pub quantity: u32,
}

#[derive(Deserialize)]
pub(super) struct GoodsIssued {
    pub sku: String,
    pub quantity: u32,
}

#[derive(Serialize, Deserialize)]
pub(super) struct StockAdjusted {
    pub sku: String,
    pub counted_quantity: u32,
    pub difference: i64,
    pub reason: String,
    pub occurred_at: i64,
}
