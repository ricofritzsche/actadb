use super::MovementKind;

#[derive(Debug, PartialEq, Eq)]
pub struct StockMovement {
    pub occurred_at: i64,
    pub kind: MovementKind,
    pub change: i64,
    pub balance: i64,
}
