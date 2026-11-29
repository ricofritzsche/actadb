use super::StockMovement;

#[derive(Debug, PartialEq, Eq)]
pub struct StockMovements {
    pub sku: String,
    pub movements: Vec<StockMovement>,
}
