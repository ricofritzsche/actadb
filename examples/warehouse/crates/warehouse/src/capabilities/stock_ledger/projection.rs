use actadb::{EventRecord, Query};

use super::events::{
    GOODS_ISSUED, GOODS_RECEIVED, GoodsIssued, GoodsReceived, STOCK_ADJUSTED, StockAdjusted,
};
use super::{MovementKind, StockLedgerError, StockMovement, StockMovements};

/// Names the stock movement events; does not query the store.
pub(super) fn query() -> Query {
    Query::event_types([GOODS_RECEIVED, GOODS_ISSUED, STOCK_ADJUSTED])
}

/// Computes one item's movements and balances in record order; performs no I/O.
pub(super) fn fold(records: &[EventRecord], sku: &str) -> Result<StockMovements, StockLedgerError> {
    let mut movements = Vec::new();
    let mut balance = 0;
    for record in records {
        let decode_error = |error: rmp_serde::decode::Error| StockLedgerError::Payload {
            position: record.position,
            message: error.to_string(),
        };
        let (item, occurred_at, kind, change) = match record.event_type.as_str() {
            GOODS_RECEIVED => {
                let event: GoodsReceived =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                (
                    event.sku,
                    event.occurred_at,
                    MovementKind::Receipt,
                    i64::from(event.quantity),
                )
            }
            GOODS_ISSUED => {
                let event: GoodsIssued =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                (
                    event.sku,
                    event.occurred_at,
                    MovementKind::Issue,
                    -i64::from(event.quantity),
                )
            }
            STOCK_ADJUSTED => {
                let event: StockAdjusted =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                (
                    event.sku,
                    event.occurred_at,
                    MovementKind::Adjustment,
                    event.difference,
                )
            }
            _ => {
                return Err(StockLedgerError::UnexpectedEventType {
                    position: record.position,
                    event_type: record.event_type.clone(),
                });
            }
        };
        if item == sku {
            balance += change;
            movements.push(StockMovement {
                occurred_at,
                kind,
                change,
                balance,
            });
        }
    }
    Ok(StockMovements {
        sku: sku.to_owned(),
        movements,
    })
}
