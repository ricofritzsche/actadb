use actadb::{EventRecord, Query};

use super::ReserveStockError;
use super::events::{
    GOODS_RECEIVED, GoodsReceived, RESERVATION_RELEASED, ReservationReleased, STOCK_ADJUSTED,
    STOCK_RESERVED, StockAdjusted, StockReserved,
};

pub(super) struct ReserveStockContext {
    pub available: u64,
}

/// Names the events read by the fold; does not query the store.
pub(super) fn query() -> Query {
    Query::event_types([
        GOODS_RECEIVED,
        STOCK_RESERVED,
        RESERVATION_RELEASED,
        STOCK_ADJUSTED,
    ])
}

/// Computes available stock for one item, flooring negative totals at zero; performs no I/O.
pub(super) fn fold(
    records: &[EventRecord],
    sku: &str,
) -> Result<ReserveStockContext, ReserveStockError> {
    let mut available = 0_i128;
    for record in records {
        let decode_error = |error: rmp_serde::decode::Error| ReserveStockError::StoredPayload {
            position: record.position,
            message: error.to_string(),
        };
        match record.event_type.as_str() {
            GOODS_RECEIVED => {
                let event: GoodsReceived =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                if event.sku == sku {
                    available += i128::from(event.quantity);
                }
            }
            STOCK_RESERVED => {
                let event: StockReserved =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                if event.sku == sku {
                    available -= i128::from(event.quantity);
                }
            }
            RESERVATION_RELEASED => {
                let event: ReservationReleased =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                if event.sku == sku {
                    available += i128::from(event.quantity);
                }
            }
            STOCK_ADJUSTED => {
                let event: StockAdjusted =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                if event.sku == sku {
                    available += i128::from(event.difference);
                }
            }
            _ => {
                return Err(ReserveStockError::UnexpectedEventType {
                    position: record.position,
                    event_type: record.event_type.clone(),
                });
            }
        }
    }
    Ok(ReserveStockContext {
        available: available.max(0) as u64,
    })
}
