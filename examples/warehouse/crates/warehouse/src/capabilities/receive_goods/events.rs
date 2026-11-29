use serde::Serialize;

pub(super) const GOODS_RECEIVED: &str = "GoodsReceived";

#[derive(Serialize)]
pub(super) struct GoodsReceived {
    pub sku: String,
    pub quantity: u32,
    pub reference: String,
    pub occurred_at: i64,
}
