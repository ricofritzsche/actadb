use actadb::{EventRecord, Query};

use super::events::{
    GOODS_ISSUED, GoodsIssued, RESERVATION_RELEASED, ReservationReleased, STOCK_RESERVED,
    StockReserved,
};
use super::{ReleaseReservationError, ReservationId};

#[derive(Debug, PartialEq, Eq)]
pub(super) enum ReleaseReservationContext {
    NotFound,
    Open { sku: String, quantity: u32 },
    Issued,
    Released,
}

/// Names the events read by the fold; does not query the store.
pub(super) fn query() -> Query {
    Query::event_types([STOCK_RESERVED, GOODS_ISSUED, RESERVATION_RELEASED])
}

/// Computes the state of one reservation from records; performs no I/O.
pub(super) fn fold(
    records: &[EventRecord],
    reservation_id: &ReservationId,
) -> Result<ReleaseReservationContext, ReleaseReservationError> {
    let mut reservation = None;
    let mut terminal = None;
    for record in records {
        let decode_error =
            |error: rmp_serde::decode::Error| ReleaseReservationError::StoredPayload {
                position: record.position,
                message: error.to_string(),
            };
        match record.event_type.as_str() {
            STOCK_RESERVED => {
                let event: StockReserved =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                if event.reservation_id == reservation_id.0 {
                    reservation = Some((event.sku, event.quantity));
                }
            }
            GOODS_ISSUED => {
                let event: GoodsIssued =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                if event.reservation_id == reservation_id.0 {
                    terminal = Some(ReleaseReservationContext::Issued);
                }
            }
            RESERVATION_RELEASED => {
                let event: ReservationReleased =
                    rmp_serde::from_slice(&record.payload).map_err(decode_error)?;
                if event.reservation_id == reservation_id.0 {
                    terminal = Some(ReleaseReservationContext::Released);
                }
            }
            _ => {
                return Err(ReleaseReservationError::UnexpectedEventType {
                    position: record.position,
                    event_type: record.event_type.clone(),
                });
            }
        }
    }
    Ok(match reservation {
        None => ReleaseReservationContext::NotFound,
        Some((sku, quantity)) => {
            terminal.unwrap_or(ReleaseReservationContext::Open { sku, quantity })
        }
    })
}
