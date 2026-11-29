use serde::Serialize;

#[derive(Serialize)]
pub(crate) struct StockLevelItem {
    pub sku: String,
    pub on_hand: u64,
    pub reserved: u64,
    pub available: u64,
}
