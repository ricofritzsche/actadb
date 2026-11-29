use std::collections::BTreeMap;

use actadb::{Checkpoint, EventRecord};

use super::context::IssueGoodsContext;
use super::events::{
    GOODS_ISSUED, GOODS_RECEIVED, GoodsIssued, GoodsReceived, RESERVATION_RELEASED,
    ReservationReleased, STOCK_ADJUSTED, STOCK_RESERVED, StockAdjusted, StockReserved,
};
use super::{IssueGoodsError, ReservationId};

/// What Issue Goods keeps between requests: every reservation with its item and quantity,
/// the reservations that are closed, the stock on hand of every item, and the checkpoint
/// of its last read.
#[derive(Default)]
pub(crate) struct KeptContext {
    reservations: BTreeMap<String, (String, u32)>,
    /// A closed reservation: `true` when it was issued, `false` when it was released.
    closed: BTreeMap<String, bool>,
    on_hand: BTreeMap<String, i64>,
    pub(super) checkpoint: Option<Checkpoint>,
}

impl KeptContext {
    /// Adds the records of one read in their order; performs no I/O. A record that cannot
    /// be read empties the kept context, so it never holds a part of a read.
    pub(super) fn add(&mut self, records: &[EventRecord]) -> Result<(), IssueGoodsError> {
        let added = records
            .iter()
            .try_for_each(|record| self.add_record(record));
        if added.is_err() {
            *self = Self::default();
        }
        added
    }

    fn add_record(&mut self, record: &EventRecord) -> Result<(), IssueGoodsError> {
        let decode_error = |error: rmp_serde::decode::Error| IssueGoodsError::StoredPayload {
            position: record.position,
            message: error.to_string(),
        };
        match record.event_type.as_str() {
            STOCK_RESERVED => {
                let event: StockReserved =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                self.reservations
                    .insert(event.reservation_id, (event.sku, event.quantity));
            }
            GOODS_ISSUED => {
                let event: GoodsIssued =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                *self.on_hand.entry(event.sku).or_default() -= i64::from(event.quantity);
                self.closed.insert(event.reservation_id, true);
            }
            RESERVATION_RELEASED => {
                let event: ReservationReleased =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                self.closed.insert(event.reservation_id, false);
            }
            GOODS_RECEIVED => {
                let event: GoodsReceived =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                *self.on_hand.entry(event.sku).or_default() += i64::from(event.quantity);
            }
            STOCK_ADJUSTED => {
                let event: StockAdjusted =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                *self.on_hand.entry(event.sku).or_default() += event.difference;
            }
            _ => {
                return Err(IssueGoodsError::UnexpectedEventType {
                    position: record.position,
                    event_type: record.event_type.clone(),
                });
            }
        }
        Ok(())
    }

    /// Computes the context of one reservation; performs no I/O.
    pub(super) fn context(&self, reservation_id: &ReservationId) -> IssueGoodsContext {
        let Some((sku, quantity)) = self.reservations.get(&reservation_id.0) else {
            return IssueGoodsContext::NotFound;
        };
        match self.closed.get(&reservation_id.0) {
            Some(true) => IssueGoodsContext::Issued,
            Some(false) => IssueGoodsContext::Released,
            None => IssueGoodsContext::Open {
                sku: sku.clone(),
                quantity: *quantity,
                on_hand: self.on_hand.get(sku).copied().unwrap_or(0),
            },
        }
    }
}
