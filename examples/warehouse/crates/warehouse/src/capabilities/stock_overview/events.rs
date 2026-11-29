use serde::Deserialize;

pub(super) const GOODS_RECEIVED: &str = "GoodsReceived";
pub(super) const STOCK_RESERVED: &str = "StockReserved";
pub(super) const GOODS_ISSUED: &str = "GoodsIssued";
pub(super) const RESERVATION_RELEASED: &str = "ReservationReleased";

#[derive(Deserialize)]
pub(super) struct GoodsReceived {
    pub sku: String,
    pub quantity: u32,
}

#[derive(Deserialize)]
pub(super) struct StockReserved {
    pub sku: String,
    pub quantity: u32,
}

#[derive(Deserialize)]
pub(super) struct GoodsIssued {
    pub sku: String,
    pub quantity: u32,
}

#[derive(Deserialize)]
pub(super) struct ReservationReleased {
    pub sku: String,
    pub quantity: u32,
}

pub(super) const STOCK_ADJUSTED: &str = "StockAdjusted";

#[derive(Deserialize)]
pub(super) struct StockAdjusted {
    pub sku: String,
    pub difference: i64,
}
