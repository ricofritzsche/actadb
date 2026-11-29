#[derive(Debug, PartialEq, Eq)]
pub struct StockLevel {
    pub sku: String,
    pub on_hand: u64,
    pub reserved: u64,
    pub available: u64,
}
