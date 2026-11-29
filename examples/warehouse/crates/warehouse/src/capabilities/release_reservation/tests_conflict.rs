use std::thread;

use actadb::Query;
use providers::{BarrierClock, SequenceSource};

use super::tests_process::seed;
use super::{
    ReleaseReservation, ReservationId, ReservationRelease, ReservationReleaseRejection,
    process_release_reservation,
};
use crate::Warehouse;

fn overlap(warehouse: &Warehouse) -> Vec<ReservationRelease> {
    thread::scope(|scope| {
        let run = || {
            process_release_reservation(
                ReleaseReservation {
                    reservation_id: ReservationId("id-1".to_owned()),
                },
                warehouse,
            )
            .unwrap()
        };
        let first = scope.spawn(run);
        let second = scope.spawn(run);
        vec![first.join().unwrap(), second.join().unwrap()]
    })
}

#[test]
fn concurrent_releases_release_once_and_reject_once_after_retry() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("events.redb");
    let warehouse =
        Warehouse::open(&path, BarrierClock::new(2, 1000), SequenceSource::new()).unwrap();
    seed(&warehouse);
    let results = overlap(&warehouse);
    assert_eq!(results.len(), 2);
    assert_eq!(
        results
            .iter()
            .filter(|result| **result == ReservationRelease::Released)
            .count(),
        1
    );
    assert_eq!(
        results
            .iter()
            .filter(|result| **result
                == ReservationRelease::Rejected(ReservationReleaseRejection::AlreadyReleased))
            .count(),
        1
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
fn one_attempt_releases_once_and_leaves_the_conflicting_command_not_processed() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("events.redb");
    let mut warehouse =
        Warehouse::open(&path, BarrierClock::new(2, 1000), SequenceSource::new()).unwrap();
    warehouse.retry_attempts = 1;
    seed(&warehouse);
    let results = overlap(&warehouse);
    assert_eq!(results.len(), 2);
    assert_eq!(
        results
            .iter()
            .filter(|result| **result == ReservationRelease::Released)
            .count(),
        1
    );
    assert_eq!(
        results
            .iter()
            .filter(|result| **result == ReservationRelease::NotProcessed)
            .count(),
        1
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
