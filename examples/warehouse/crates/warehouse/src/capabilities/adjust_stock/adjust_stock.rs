use super::context::AdjustStockContext;
use super::events::StockAdjusted;
use super::{AdjustStock, StockAdjustment};

/// Computes the difference and one count event, including equal counts; performs no I/O.
pub(super) fn adjust_stock(
    command: &AdjustStock,
    context: &AdjustStockContext,
    occurred_at: i64,
) -> (StockAdjustment, Vec<StockAdjusted>) {
    let event = StockAdjusted {
        sku: command.sku.clone(),
        counted_quantity: command.counted_quantity,
        difference: i64::from(command.counted_quantity) - context.on_hand,
        reason: command.reason.stored_text().to_owned(),
        occurred_at,
    };
    (StockAdjustment::Adjusted, vec![event])
}
