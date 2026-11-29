use std::collections::BTreeMap;

use actadb::{Checkpoint, EventRecord};

use super::ReserveStockError;
use super::context::ReserveStockContext;
use super::events::{
    GOODS_RECEIVED, GoodsReceived, RESERVATION_RELEASED, ReservationReleased, STOCK_ADJUSTED,
    STOCK_RESERVED, StockAdjusted, StockReserved,
};

/// What Reserve Stock keeps between requests: the available stock of every item and the
/// checkpoint of its last read.
#[derive(Default)]
pub(crate) struct KeptContext {
    available: BTreeMap<String, i128>,
    pub(super) checkpoint: Option<Checkpoint>,
}

impl KeptContext {
    /// Adds the records of one read in their order; performs no I/O. A record that cannot
    /// be read empties the kept context, so it never holds a part of a read.
    pub(super) fn add(&mut self, records: &[EventRecord]) -> Result<(), ReserveStockError> {
        let added = records
            .iter()
            .try_for_each(|record| self.add_record(record));
        if added.is_err() {
            *self = Self::default();
        }
        added
    }

    fn add_record(&mut self, record: &EventRecord) -> Result<(), ReserveStockError> {
        let decode_error = |error: rmp_serde::decode::Error| ReserveStockError::StoredPayload {
            position: record.position,
            message: error.to_string(),
        };
        let (sku, change) = match record.event_type.as_str() {
            GOODS_RECEIVED => {
                let event: GoodsReceived =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                (event.sku, i128::from(event.quantity))
            }
            STOCK_RESERVED => {
                let event: StockReserved =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                (event.sku, -i128::from(event.quantity))
            }
            RESERVATION_RELEASED => {
                let event: ReservationReleased =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                (event.sku, i128::from(event.quantity))
            }
            STOCK_ADJUSTED => {
                let event: StockAdjusted =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                (event.sku, i128::from(event.difference))
            }
            _ => {
                return Err(ReserveStockError::UnexpectedEventType {
                    position: record.position,
                    event_type: record.event_type.clone(),
                });
            }
        };
        *self.available.entry(sku).or_default() += change;
        Ok(())
    }

    /// Computes the context of one item, flooring a negative total at zero; performs no I/O.
    pub(super) fn context(&self, sku: &str) -> ReserveStockContext {
        let available = self.available.get(sku).copied().unwrap_or(0);
        ReserveStockContext {
            available: available.max(0) as u64,
        }
    }
}
