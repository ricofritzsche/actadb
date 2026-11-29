use serde::Serialize;
use warehouse::capabilities::stock_ledger::MovementKind;

#[derive(Serialize)]
pub(crate) struct StockMovementItem {
    pub occurred_at: i64,
    pub kind: &'static str,
    pub change: i64,
    pub balance: i64,
}

/// Maps a movement kind to response text; does not compute a movement.
pub(super) fn movement_kind_text(kind: MovementKind) -> &'static str {
    match kind {
        MovementKind::Receipt => "receipt",
        MovementKind::Issue => "issue",
        MovementKind::Adjustment => "adjustment",
    }
}
