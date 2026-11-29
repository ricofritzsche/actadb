use super::context::ReleaseReservationContext;
use super::release_reservation::release_reservation;
use super::{ReleaseReservation, ReservationId, ReservationRelease, ReservationReleaseRejection};

fn command() -> ReleaseReservation {
    ReleaseReservation {
        reservation_id: ReservationId("id-1".to_owned()),
    }
}

#[test]
fn open_reservation_releases_the_whole_quantity_with_one_complete_event() {
    let (result, events) = release_reservation(
        &command(),
        &ReleaseReservationContext::Open {
            sku: "A-1".to_owned(),
            quantity: 3,
        },
        1000,
    );
    assert_eq!(result, ReservationRelease::Released);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].reservation_id, "id-1");
    assert_eq!(events[0].sku, "A-1");
    assert_eq!(events[0].quantity, 3);
    assert_eq!(events[0].occurred_at, 1000);
}

#[test]
fn missing_reservation_is_rejected_without_events() {
    let (result, events) =
        release_reservation(&command(), &ReleaseReservationContext::NotFound, 1000);
    assert_eq!(
        result,
        ReservationRelease::Rejected(ReservationReleaseRejection::ReservationNotFound)
    );
    assert!(events.is_empty());
}

#[test]
fn issued_reservation_is_rejected_without_events() {
    let (result, events) =
        release_reservation(&command(), &ReleaseReservationContext::Issued, 1000);
    assert_eq!(
        result,
        ReservationRelease::Rejected(ReservationReleaseRejection::AlreadyIssued)
    );
    assert!(events.is_empty());
}

#[test]
fn released_reservation_is_rejected_without_events() {
    let (result, events) =
        release_reservation(&command(), &ReleaseReservationContext::Released, 1000);
    assert_eq!(
        result,
        ReservationRelease::Rejected(ReservationReleaseRejection::AlreadyReleased)
    );
    assert!(events.is_empty());
}
