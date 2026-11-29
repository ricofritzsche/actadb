use serde::{Deserialize, Serialize};

pub(super) const STOCK_RESERVED: &str = "StockReserved";
pub(super) const GOODS_ISSUED: &str = "GoodsIssued";
pub(super) const RESERVATION_RELEASED: &str = "ReservationReleased";

#[derive(Deserialize)]
pub(super) struct StockReserved {
    pub reservation_id: String,
    pub sku: String,
    pub quantity: u32,
}

#[derive(Serialize, Deserialize)]
pub(super) struct GoodsIssued {
    pub reservation_id: String,
    pub sku: String,
    pub quantity: u32,
    pub occurred_at: i64,
}

#[derive(Deserialize)]
pub(super) struct ReservationReleased {
    pub reservation_id: String,
}

pub(super) const GOODS_RECEIVED: &str = "GoodsReceived";
pub(super) const STOCK_ADJUSTED: &str = "StockAdjusted";

#[derive(Deserialize)]
pub(super) struct GoodsReceived {
    pub sku: String,
    pub quantity: u32,
}

#[derive(Deserialize)]
pub(super) struct StockAdjusted {
    pub sku: String,
    pub difference: i64,
}
