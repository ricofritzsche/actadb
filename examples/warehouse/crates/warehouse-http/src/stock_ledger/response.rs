use serde::Serialize;
use warehouse::capabilities::stock_ledger::StockMovements;

use super::movement::{StockMovementItem, movement_kind_text};

#[derive(Serialize)]
pub(crate) struct StockMovementsResponse {
    pub sku: String,
    pub movements: Vec<StockMovementItem>,
}

impl From<StockMovements> for StockMovementsResponse {
    /// Translates movements in their given order; does not compute balances or sort movements.
    fn from(movements: StockMovements) -> Self {
        Self {
            sku: movements.sku,
            movements: movements
                .movements
                .into_iter()
                .map(|movement| StockMovementItem {
                    occurred_at: movement.occurred_at,
                    kind: movement_kind_text(movement.kind),
                    change: movement.change,
                    balance: movement.balance,
                })
                .collect(),
        }
    }
}
