use actadb::{Commit, Event};

use crate::Warehouse;

use super::context::{fold, query};
use super::events::RESERVATION_RELEASED;
use super::release_reservation::release_reservation;
use super::{ReleaseReservation, ReleaseReservationError, ReservationRelease};

/// Releases an open reservation with conditional append and bounded retry; does not release partially.
pub fn process_release_reservation(
    command: ReleaseReservation,
    warehouse: &Warehouse,
) -> Result<ReservationRelease, ReleaseReservationError> {
    for _attempt in 1..=warehouse.retry_attempts {
        let selection = warehouse
            .store
            .query(&query())
            .map_err(ReleaseReservationError::Store)?;
        let context = fold(&selection.records, &command.reservation_id)?;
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
            Commit::Appended { .. } => {
                return Ok(result);
            }
            Commit::Conflict => continue,
        }
    }
    Ok(ReservationRelease::NotProcessed)
}
