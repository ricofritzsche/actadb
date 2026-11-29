use std::collections::BTreeMap;

use actadb::{Checkpoint, EventRecord};

use super::AdjustStockError;
use super::context::AdjustStockContext;
use super::events::{
    GOODS_ISSUED, GOODS_RECEIVED, GoodsIssued, GoodsReceived, STOCK_ADJUSTED, StockAdjusted,
};

/// What Adjust Stock keeps between requests: the stock on hand of every item and the
/// checkpoint of its last read.
#[derive(Default)]
pub(crate) struct KeptContext {
    on_hand: BTreeMap<String, i64>,
    pub(super) checkpoint: Option<Checkpoint>,
}

impl KeptContext {
    /// Adds the records of one read in their order; performs no I/O. A record that cannot
    /// be read empties the kept context, so it never holds a part of a read.
    pub(super) fn add(&mut self, records: &[EventRecord]) -> Result<(), AdjustStockError> {
        let added = records
            .iter()
            .try_for_each(|record| self.add_record(record));
        if added.is_err() {
            *self = Self::default();
        }
        added
    }

    fn add_record(&mut self, record: &EventRecord) -> Result<(), AdjustStockError> {
        let decode_error = |error: rmp_serde::decode::Error| AdjustStockError::StoredPayload {
            position: record.position,
            message: error.to_string(),
        };
        let (sku, change) = match record.event_type.as_str() {
            GOODS_RECEIVED => {
                let event: GoodsReceived =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                (event.sku, i64::from(event.quantity))
            }
            GOODS_ISSUED => {
                let event: GoodsIssued =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                (event.sku, -i64::from(event.quantity))
            }
            STOCK_ADJUSTED => {
                let event: StockAdjusted =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                (event.sku, event.difference)
            }
            _ => {
                return Err(AdjustStockError::UnexpectedEventType {
                    position: record.position,
                    event_type: record.event_type.clone(),
                });
            }
        };
        *self.on_hand.entry(sku).or_default() += change;
        Ok(())
    }

    /// Computes the context of one item; performs no I/O.
    pub(super) fn context(&self, sku: &str) -> AdjustStockContext {
        AdjustStockContext {
            on_hand: self.on_hand.get(sku).copied().unwrap_or(0),
        }
    }
}
