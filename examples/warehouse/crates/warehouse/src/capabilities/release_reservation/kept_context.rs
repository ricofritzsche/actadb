use std::collections::BTreeMap;

use actadb::{Checkpoint, EventRecord};

use super::context::ReleaseReservationContext;
use super::events::{
    GOODS_ISSUED, GoodsIssued, RESERVATION_RELEASED, ReservationReleased, STOCK_RESERVED,
    StockReserved,
};
use super::{ReleaseReservationError, ReservationId};

/// What Release Reservation keeps between requests: every reservation with its item and
/// quantity, the reservations that are closed, and the checkpoint of its last read.
#[derive(Default)]
pub(crate) struct KeptContext {
    reservations: BTreeMap<String, (String, u32)>,
    /// A closed reservation: `true` when it was issued, `false` when it was released.
    closed: BTreeMap<String, bool>,
    pub(super) checkpoint: Option<Checkpoint>,
}

impl KeptContext {
    /// Adds the records of one read in their order; performs no I/O. A record that cannot
    /// be read empties the kept context, so it never holds a part of a read.
    pub(super) fn add(&mut self, records: &[EventRecord]) -> Result<(), ReleaseReservationError> {
        let added = records
            .iter()
            .try_for_each(|record| self.add_record(record));
        if added.is_err() {
            *self = Self::default();
        }
        added
    }

    fn add_record(&mut self, record: &EventRecord) -> Result<(), ReleaseReservationError> {
        let decode_error =
            |error: rmp_serde::decode::Error| ReleaseReservationError::StoredPayload {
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
                self.closed.insert(event.reservation_id, true);
            }
            RESERVATION_RELEASED => {
                let event: ReservationReleased =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                self.closed.insert(event.reservation_id, false);
            }
            _ => {
                return Err(ReleaseReservationError::UnexpectedEventType {
                    position: record.position,
                    event_type: record.event_type.clone(),
                });
            }
        }
        Ok(())
    }

    /// Computes the context of one reservation; performs no I/O.
    pub(super) fn context(&self, reservation_id: &ReservationId) -> ReleaseReservationContext {
        let Some((sku, quantity)) = self.reservations.get(&reservation_id.0) else {
            return ReleaseReservationContext::NotFound;
        };
        match self.closed.get(&reservation_id.0) {
            Some(true) => ReleaseReservationContext::Issued,
            Some(false) => ReleaseReservationContext::Released,
            None => ReleaseReservationContext::Open {
                sku: sku.clone(),
                quantity: *quantity,
            },
        }
    }
}
