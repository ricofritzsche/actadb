use std::collections::BTreeMap;

use actadb::{Checkpoint, EventRecord};

use super::events::{
    GOODS_ISSUED, GOODS_RECEIVED, GoodsIssued, GoodsReceived, RESERVATION_RELEASED,
    ReservationReleased, STOCK_ADJUSTED, STOCK_RESERVED, StockAdjusted, StockReserved,
};
use super::{StockLevel, StockLevels, StockOverviewError};

/// What Stock Overview keeps between requests: the on-hand and the reserved quantity of
/// every item and the checkpoint of its last read.
#[derive(Default)]
pub(crate) struct KeptProjection {
    quantities: BTreeMap<String, (u64, u64)>,
    pub(super) checkpoint: Option<Checkpoint>,
}

impl KeptProjection {
    /// Adds the records of one read in their order; performs no I/O. A record that cannot
    /// be read empties the kept projection, so it never holds a part of a read.
    pub(super) fn add(&mut self, records: &[EventRecord]) -> Result<(), StockOverviewError> {
        let added = records
            .iter()
            .try_for_each(|record| self.add_record(record));
        if added.is_err() {
            *self = Self::default();
        }
        added
    }

    fn add_record(&mut self, record: &EventRecord) -> Result<(), StockOverviewError> {
        let decode_error = |error: rmp_serde::decode::Error| StockOverviewError::Payload {
            position: record.position,
            message: error.to_string(),
        };
        match record.event_type.as_str() {
            GOODS_RECEIVED => {
                let event: GoodsReceived =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                self.quantities.entry(event.sku).or_default().0 += u64::from(event.quantity);
            }
            STOCK_RESERVED => {
                let event: StockReserved =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                self.quantities.entry(event.sku).or_default().1 += u64::from(event.quantity);
            }
            GOODS_ISSUED => {
                let event: GoodsIssued =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                let (on_hand, reserved) = self.quantities.entry(event.sku).or_default();
                *on_hand = on_hand.saturating_sub(u64::from(event.quantity));
                *reserved = reserved.saturating_sub(u64::from(event.quantity));
            }
            RESERVATION_RELEASED => {
                let event: ReservationReleased =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                let (_, reserved) = self.quantities.entry(event.sku).or_default();
                *reserved = reserved.saturating_sub(u64::from(event.quantity));
            }
            STOCK_ADJUSTED => {
                let event: StockAdjusted =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                let (on_hand, _) = self.quantities.entry(event.sku).or_default();
                *on_hand = on_hand.saturating_add_signed(event.difference);
            }
            _ => {
                return Err(StockOverviewError::UnexpectedEventType {
                    position: record.position,
                    event_type: record.event_type.clone(),
                });
            }
        }
        Ok(())
    }

    /// Lists on-hand, reserved and available stock in byte order of SKU; performs no I/O.
    pub(super) fn levels(&self) -> StockLevels {
        let items = self
            .quantities
            .iter()
            .map(|(sku, (on_hand, reserved))| StockLevel {
                sku: sku.clone(),
                on_hand: *on_hand,
                reserved: *reserved,
                available: on_hand.saturating_sub(*reserved),
            })
            .collect();
        StockLevels { items }
    }
}
