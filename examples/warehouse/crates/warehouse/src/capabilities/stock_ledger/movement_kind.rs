#[derive(Debug, PartialEq, Eq)]
pub enum MovementKind {
    Receipt,
    Issue,
    Adjustment,
}
