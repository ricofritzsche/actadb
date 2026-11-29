use std::collections::BTreeMap;

use actadb::{EventRecord, Query};

use super::events::{
    GOODS_ISSUED, GOODS_RECEIVED, GoodsIssued, GoodsReceived, RESERVATION_RELEASED,
    ReservationReleased, STOCK_ADJUSTED, STOCK_RESERVED, StockAdjusted, StockReserved,
};
use super::{StockLevel, StockLevels, StockOverviewError};

/// Builds the stock event query without reading the store.
pub(super) fn query() -> Query {
    Query::event_types([
        GOODS_RECEIVED,
        STOCK_RESERVED,
        GOODS_ISSUED,
        RESERVATION_RELEASED,
        STOCK_ADJUSTED,
    ])
}

/// Sums on-hand and reserved stock in byte order of SKU; performs no I/O.
pub(super) fn fold(records: &[EventRecord]) -> Result<StockLevels, StockOverviewError> {
    let mut quantities = BTreeMap::<String, (u64, u64)>::new();
    for record in records {
        let decode_error = |error: rmp_serde::decode::Error| StockOverviewError::Payload {
            position: record.position,
            message: error.to_string(),
        };
        match record.event_type.as_str() {
            GOODS_RECEIVED => {
                let event: GoodsReceived =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                quantities.entry(event.sku).or_default().0 += u64::from(event.quantity);
            }
            STOCK_RESERVED => {
                let event: StockReserved =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                quantities.entry(event.sku).or_default().1 += u64::from(event.quantity);
            }
            GOODS_ISSUED => {
                let event: GoodsIssued =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                let (on_hand, reserved) = quantities.entry(event.sku).or_default();
                *on_hand = on_hand.saturating_sub(u64::from(event.quantity));
                *reserved = reserved.saturating_sub(u64::from(event.quantity));
            }
            RESERVATION_RELEASED => {
                let event: ReservationReleased =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                let (_, reserved) = quantities.entry(event.sku).or_default();
                *reserved = reserved.saturating_sub(u64::from(event.quantity));
            }
            STOCK_ADJUSTED => {
                let event: StockAdjusted =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                let (on_hand, _) = quantities.entry(event.sku).or_default();
                *on_hand = on_hand.saturating_add_signed(event.difference);
            }
            _ => {
                return Err(StockOverviewError::UnexpectedEventType {
                    position: record.position,
                    event_type: record.event_type.clone(),
                });
            }
        }
    }
    let items = quantities
        .into_iter()
        .map(|(sku, (on_hand, reserved))| StockLevel {
            sku,
            on_hand,
            reserved,
            available: on_hand.saturating_sub(reserved),
        })
        .collect();
    Ok(StockLevels { items })
}
