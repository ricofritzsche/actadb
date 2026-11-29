use super::context::ReleaseReservationContext;
use super::events::ReservationReleased;
use super::{ReleaseReservation, ReservationRelease, ReservationReleaseRejection};

/// Computes a complete reservation release and its event; performs no I/O.
pub(super) fn release_reservation(
    command: &ReleaseReservation,
    context: &ReleaseReservationContext,
    occurred_at: i64,
) -> (ReservationRelease, Vec<ReservationReleased>) {
    match context {
        ReleaseReservationContext::Open { sku, quantity } => (
            ReservationRelease::Released,
            vec![ReservationReleased {
                reservation_id: command.reservation_id.0.clone(),
                sku: sku.clone(),
                quantity: *quantity,
                occurred_at,
            }],
        ),
        ReleaseReservationContext::NotFound => (
            ReservationRelease::Rejected(ReservationReleaseRejection::ReservationNotFound),
            vec![],
        ),
        ReleaseReservationContext::Issued => (
            ReservationRelease::Rejected(ReservationReleaseRejection::AlreadyIssued),
            vec![],
        ),
        ReleaseReservationContext::Released => (
            ReservationRelease::Rejected(ReservationReleaseRejection::AlreadyReleased),
            vec![],
        ),
    }
}
