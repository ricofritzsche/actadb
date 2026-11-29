use super::adjust_stock::adjust_stock;
use super::context::{fold, query};
use super::events::STOCK_ADJUSTED;
use super::{AdjustStock, AdjustStockError, StockAdjustment};
use crate::Warehouse;
use actadb::{Commit, Event};

/// Stores each count with its current difference and bounded retry; does not reject a count.
pub fn process_adjust_stock(
    command: AdjustStock,
    warehouse: &Warehouse,
) -> Result<StockAdjustment, AdjustStockError> {
    for _attempt in 1..=warehouse.retry_attempts {
        let selection = warehouse
            .store
            .query(&query())
            .map_err(AdjustStockError::Store)?;
        let context = fold(&selection.records, &command.sku)?;
        let occurred_at = warehouse.clock.now_ms();
        let (result, events) = adjust_stock(&command, &context, occurred_at);
        let events = events
            .iter()
            .map(|event| {
                let payload = rmp_serde::to_vec_named(event)
                    .map_err(|error| AdjustStockError::Payload(error.to_string()))?;
                Ok(Event {
                    event_type: STOCK_ADJUSTED.to_owned(),
                    payload,
                })
            })
            .collect::<Result<Vec<_>, AdjustStockError>>()?;
        match warehouse
            .store
            .append(events, Some(selection.token))
            .map_err(AdjustStockError::Store)?
        {
            Commit::Appended { .. } => {
                return Ok(result);
            }
            Commit::Conflict => continue,
        }
    }
    Ok(StockAdjustment::NotProcessed)
}
