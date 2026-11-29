use actadb::{Commit, Event, Query};
use providers::{FixedClock, SequenceSource};

use super::tests_context::{RECEIPT, RELEASE, RESERVATION};
use super::{
    ReleaseReservation, ReservationId, ReservationRelease, ReservationReleaseRejection,
    process_release_reservation,
};
use crate::Warehouse;

fn command(reservation_id: &str) -> ReleaseReservation {
    ReleaseReservation {
        reservation_id: ReservationId(reservation_id.to_owned()),
    }
}

fn warehouse(directory: &tempfile::TempDir) -> Warehouse {
    let path = directory.path().join("events.redb");
    Warehouse::open(&path, FixedClock(1000), SequenceSource::new()).unwrap()
}

pub(super) fn seed(warehouse: &Warehouse) {
    assert_eq!(
        warehouse
            .store
            .append(
                vec![
                    Event {
                        event_type: "GoodsReceived".to_owned(),
                        payload: RECEIPT.to_vec()
                    },
                    Event {
                        event_type: "StockReserved".to_owned(),
                        payload: RESERVATION.to_vec()
                    },
                ],
                None
            )
            .unwrap(),
        Commit::Appended {
            first_position: 1,
            last_position: 2
        }
    );
}

#[test]
fn open_reservation_stores_exact_release_payload_at_position_three() {
    let directory = tempfile::tempdir().unwrap();
    let warehouse = warehouse(&directory);
    seed(&warehouse);
    assert_eq!(
        process_release_reservation(command("id-1"), &warehouse).unwrap(),
        ReservationRelease::Released
    );
    let selection = warehouse
        .store
        .query(&Query::event_types(["ReservationReleased"]))
        .unwrap();
    assert_eq!(selection.records.len(), 1);
    assert_eq!(selection.records[0].position, 3);
    assert_eq!(selection.records[0].event_type, "ReservationReleased");
    assert_eq!(selection.records[0].payload, RELEASE);
    assert_eq!(selection.records[0].payload.len(), 54);
}

#[test]
fn repeated_release_is_rejected_and_leaves_exactly_one_release() {
    let directory = tempfile::tempdir().unwrap();
    let warehouse = warehouse(&directory);
    seed(&warehouse);
    assert_eq!(
        process_release_reservation(command("id-1"), &warehouse).unwrap(),
        ReservationRelease::Released
    );
    assert_eq!(
        process_release_reservation(command("id-1"), &warehouse).unwrap(),
        ReservationRelease::Rejected(ReservationReleaseRejection::AlreadyReleased)
    );
    assert_eq!(
        warehouse
            .store
            .query(&Query::event_types(["ReservationReleased"]))
            .unwrap()
            .records
            .len(),
        1
    );
}

#[test]
fn unknown_reservation_is_rejected() {
    let directory = tempfile::tempdir().unwrap();
    let warehouse = warehouse(&directory);
    seed(&warehouse);
    assert_eq!(
        process_release_reservation(command("id-9"), &warehouse).unwrap(),
        ReservationRelease::Rejected(ReservationReleaseRejection::ReservationNotFound)
    );
}

#[test]
fn issued_reservation_is_rejected_without_storing_a_release() {
    let directory = tempfile::tempdir().unwrap();
    let warehouse = warehouse(&directory);
    seed(&warehouse);
    assert_eq!(
        warehouse
            .store
            .append(
                vec![Event {
                    event_type: "GoodsIssued".to_owned(),
                    payload: RELEASE.to_vec(),
                }],
                None
            )
            .unwrap(),
        Commit::Appended {
            first_position: 3,
            last_position: 3
        }
    );
    assert_eq!(
        process_release_reservation(command("id-1"), &warehouse).unwrap(),
        ReservationRelease::Rejected(ReservationReleaseRejection::AlreadyIssued)
    );
    assert!(
        warehouse
            .store
            .query(&Query::event_types(["ReservationReleased"]))
            .unwrap()
            .records
            .is_empty()
    );
}
