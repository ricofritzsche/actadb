use std::thread;

use actadb::{Event, Query};
use providers::{FixedClock, PausingClock, SequenceSource};

use super::tests_context::RELEASE;
use super::tests_process::seed;
use super::{
    ReleaseReservation, ReservationId, ReservationRelease, ReservationReleaseRejection,
    process_release_reservation,
};
use crate::Warehouse;

fn release(warehouse: &Warehouse) -> ReservationRelease {
    process_release_reservation(
        ReleaseReservation {
            reservation_id: ReservationId("id-1".to_owned()),
        },
        warehouse,
    )
    .unwrap()
}

fn release_from_outside() -> Event {
    Event {
        event_type: "ReservationReleased".to_owned(),
        payload: RELEASE.to_vec(),
    }
}

fn issue_from_outside() -> Event {
    Event {
        event_type: "GoodsIssued".to_owned(),
        payload: RELEASE.to_vec(),
    }
}

/// Releases reservation id-1 and stores `event` after each of the first `conflicts` reads.
fn release_with_records_from_outside(
    warehouse: &Warehouse,
    clock: &PausingClock,
    event: fn() -> Event,
    conflicts: usize,
    attempts: usize,
) -> ReservationRelease {
    thread::scope(|scope| {
        let command = scope.spawn(|| release(warehouse));
        for attempt in 0..attempts {
            clock.wait_for_caller();
            if attempt < conflicts {
                warehouse.store.append(vec![event()], None).unwrap();
            }
            clock.release_caller();
        }
        command.join().unwrap()
    })
}

fn releases(warehouse: &Warehouse) -> Vec<u64> {
    warehouse
        .store
        .query(&Query::event_types(["ReservationReleased"]))
        .unwrap()
        .records
        .iter()
        .map(|record| record.position)
        .collect()
}

fn warehouse_with_pausing_clock(directory: &tempfile::TempDir) -> (Warehouse, PausingClock) {
    let clock = PausingClock::new(1000);
    let warehouse = Warehouse::open(
        &directory.path().join("events.redb"),
        clock.clone(),
        SequenceSource::new(),
    )
    .unwrap();
    (warehouse, clock)
}

#[test]
fn two_releases_with_one_attempt_each_release_once_and_reject_once() {
    let directory = tempfile::tempdir().unwrap();
    let mut warehouse = Warehouse::open(
        &directory.path().join("events.redb"),
        FixedClock(1000),
        SequenceSource::new(),
    )
    .unwrap();
    warehouse.retry_attempts = 1;
    seed(&warehouse);
    let mut results = thread::scope(|scope| {
        let first = scope.spawn(|| release(&warehouse));
        let second = scope.spawn(|| release(&warehouse));
        vec![first.join().unwrap(), second.join().unwrap()]
    });
    results.sort_by_key(|result| *result != ReservationRelease::Released);
    assert_eq!(
        results,
        [
            ReservationRelease::Released,
            ReservationRelease::Rejected(ReservationReleaseRejection::AlreadyReleased)
        ]
    );
    assert_eq!(releases(&warehouse), [3]);
}

#[test]
fn release_from_outside_after_the_read_gives_a_second_attempt_that_rejects() {
    let directory = tempfile::tempdir().unwrap();
    let (warehouse, clock) = warehouse_with_pausing_clock(&directory);
    assert_eq!(warehouse.retry_attempts, 3);
    seed(&warehouse);
    assert_eq!(
        release_with_records_from_outside(&warehouse, &clock, release_from_outside, 1, 2),
        ReservationRelease::Rejected(ReservationReleaseRejection::AlreadyReleased)
    );
    assert_eq!(releases(&warehouse), [3]);
}

#[test]
fn issue_from_outside_after_the_read_gives_a_second_attempt_that_rejects() {
    let directory = tempfile::tempdir().unwrap();
    let (warehouse, clock) = warehouse_with_pausing_clock(&directory);
    seed(&warehouse);
    assert_eq!(
        release_with_records_from_outside(&warehouse, &clock, issue_from_outside, 1, 2),
        ReservationRelease::Rejected(ReservationReleaseRejection::AlreadyIssued)
    );
    assert_eq!(releases(&warehouse), Vec::<u64>::new());
}

#[test]
fn one_attempt_and_a_release_from_outside_after_the_read_leave_the_command_not_processed() {
    let directory = tempfile::tempdir().unwrap();
    let (mut warehouse, clock) = warehouse_with_pausing_clock(&directory);
    warehouse.retry_attempts = 1;
    seed(&warehouse);
    assert_eq!(
        release_with_records_from_outside(&warehouse, &clock, release_from_outside, 1, 1),
        ReservationRelease::NotProcessed
    );
    assert_eq!(releases(&warehouse), [3]);
}
