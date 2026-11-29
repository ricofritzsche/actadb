use super::AdjustStockError;
use super::events::{
    GOODS_ISSUED, GOODS_RECEIVED, GoodsIssued, GoodsReceived, STOCK_ADJUSTED, StockAdjusted,
};
use actadb::{EventRecord, Query};

pub(super) struct AdjustStockContext {
    pub on_hand: i64,
}

/// Names exactly the events read by the fold; does not access the store.
pub(super) fn query() -> Query {
    Query::event_types([GOODS_RECEIVED, GOODS_ISSUED, STOCK_ADJUSTED])
}

/// Computes on-hand stock for the supplied item; performs no I/O.
pub(super) fn fold(
    records: &[EventRecord],
    sku: &str,
) -> Result<AdjustStockContext, AdjustStockError> {
    let mut on_hand = 0;
    for record in records {
        let decode_error = |error: rmp_serde::decode::Error| AdjustStockError::StoredPayload {
            position: record.position,
            message: error.to_string(),
        };
        match record.event_type.as_str() {
            GOODS_RECEIVED => {
                let event: GoodsReceived =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                if event.sku == sku {
                    on_hand += i64::from(event.quantity);
                }
            }
            GOODS_ISSUED => {
                let event: GoodsIssued =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                if event.sku == sku {
                    on_hand -= i64::from(event.quantity);
                }
            }
            STOCK_ADJUSTED => {
                let event: StockAdjusted =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                if event.sku == sku {
                    on_hand += event.difference;
                }
            }
            _ => {
                return Err(AdjustStockError::UnexpectedEventType {
                    position: record.position,
                    event_type: record.event_type.clone(),
                });
            }
        }
    }
    Ok(AdjustStockContext { on_hand })
}
