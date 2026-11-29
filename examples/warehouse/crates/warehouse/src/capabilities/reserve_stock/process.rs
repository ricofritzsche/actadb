use std::sync::PoisonError;

use actadb::{Commit, Event};

use crate::Warehouse;

use super::context::query;
use super::events::STOCK_RESERVED;
use super::reserve_stock::reserve_stock;
use super::{ReservationId, ReserveStock, ReserveStockError, StockReservation};

/// Reserves available stock with conditional append and bounded retry; does not validate caller text.
///
/// Kept context: the capability keeps what it built from the events between requests, reads
/// only the events after its checkpoint, and holds its lock from the read to the append.
pub fn process_reserve_stock(
    command: ReserveStock,
    warehouse: &Warehouse,
) -> Result<StockReservation, ReserveStockError> {
    let reservation_id = ReservationId(warehouse.identifiers.new_identifier());
    let mut kept = warehouse
        .reserve_stock
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    for _attempt in 1..=warehouse.retry_attempts {
        let selection = match &kept.checkpoint {
            None => warehouse.store.query(&query()),
            Some(checkpoint) => warehouse.store.query_after(checkpoint),
        }
        .map_err(ReserveStockError::Store)?;
        kept.add(&selection.records)?;
        kept.checkpoint = Some(selection.checkpoint);
        let context = kept.context(&command.sku);
        let occurred_at = warehouse.clock.now_ms();
        let (result, events) = reserve_stock(&command, &context, occurred_at, &reservation_id);
        if events.is_empty() {
            return Ok(result);
        }
        let events = events
            .iter()
            .map(|event| {
                let payload = rmp_serde::to_vec_named(event)
                    .map_err(|error| ReserveStockError::Payload(error.to_string()))?;
                Ok(Event {
                    event_type: STOCK_RESERVED.to_owned(),
                    payload,
                })
            })
            .collect::<Result<Vec<_>, ReserveStockError>>()?;
        match warehouse
            .store
            .append(events, Some(selection.token))
            .map_err(ReserveStockError::Store)?
        {
            Commit::Appended { .. } => return Ok(result),
            Commit::Conflict => continue,
        }
    }
    Ok(StockReservation::NotProcessed)
}
