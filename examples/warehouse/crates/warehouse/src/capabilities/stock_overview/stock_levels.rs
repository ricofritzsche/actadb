use super::StockLevel;

#[derive(Debug, PartialEq, Eq)]
pub struct StockLevels {
    pub items: Vec<StockLevel>,
}
