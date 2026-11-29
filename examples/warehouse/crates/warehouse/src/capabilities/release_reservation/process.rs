use std::sync::PoisonError;

use actadb::{Commit, Event};

use crate::Warehouse;

use super::context::query;
use super::events::RESERVATION_RELEASED;
use super::release_reservation::release_reservation;
use super::{ReleaseReservation, ReleaseReservationError, ReservationRelease};

/// Releases an open reservation with conditional append and bounded retry; does not release partially.
///
/// Kept context: the capability keeps what it built from the events between requests, reads
/// only the events after its checkpoint, and holds its lock from the read to the append.
pub fn process_release_reservation(
    command: ReleaseReservation,
    warehouse: &Warehouse,
) -> Result<ReservationRelease, ReleaseReservationError> {
    let mut kept = warehouse
        .release_reservation
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    for _attempt in 1..=warehouse.retry_attempts {
        let selection = match &kept.checkpoint {
            None => warehouse.store.query(&query()),
            Some(checkpoint) => warehouse.store.query_after(checkpoint),
        }
        .map_err(ReleaseReservationError::Store)?;
        kept.add(&selection.records)?;
        kept.checkpoint = Some(selection.checkpoint);
        let context = kept.context(&command.reservation_id);
        let occurred_at = warehouse.clock.now_ms();
        let (result, events) = release_reservation(&command, &context, occurred_at);
        if events.is_empty() {
            return Ok(result);
        }
        let events = events
            .iter()
            .map(|event| {
                let payload = rmp_serde::to_vec_named(event)
                    .map_err(|error| ReleaseReservationError::Payload(error.to_string()))?;
                Ok(Event {
                    event_type: RESERVATION_RELEASED.to_owned(),
                    payload,
                })
            })
            .collect::<Result<Vec<_>, ReleaseReservationError>>()?;
        match warehouse
            .store
            .append(events, Some(selection.token))
            .map_err(ReleaseReservationError::Store)?
        {
            Commit::Appended { .. } => return Ok(result),
            Commit::Conflict => continue,
        }
    }
    Ok(ReservationRelease::NotProcessed)
}
