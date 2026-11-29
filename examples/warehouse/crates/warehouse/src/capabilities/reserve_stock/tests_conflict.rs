use std::thread;

use actadb::{Event, Query};
use providers::{FixedClock, PausingClock, SequenceSource};

use super::tests_context::{RECEIPT, RESERVATION};
use super::tests_process::command;
use super::{ReservationId, StockReservation, StockReservationRejection, process_reserve_stock};
use crate::Warehouse;

pub(super) fn receipt() -> Event {
    Event {
        event_type: "GoodsReceived".to_owned(),
        payload: RECEIPT.to_vec(),
    }
}

/// Runs one reservation of 3 and stores `event` after each of the first `conflicts` reads.
fn reserve_with_records_from_outside(
    warehouse: &Warehouse,
    clock: &PausingClock,
    event: fn() -> Event,
    conflicts: usize,
    attempts: usize,
) -> StockReservation {
    thread::scope(|scope| {
        let reservation =
            scope.spawn(|| process_reserve_stock(command("A-1", 3), warehouse).unwrap());
        for attempt in 0..attempts {
            clock.wait_for_caller();
            if attempt < conflicts {
                warehouse.store.append(vec![event()], None).unwrap();
            }
            clock.release_caller();
        }
        reservation.join().unwrap()
    })
}

fn reservations(warehouse: &Warehouse) -> Vec<u64> {
    warehouse
        .store
        .query(&Query::event_types(["StockReserved"]))
        .unwrap()
        .records
        .iter()
        .map(|record| record.position)
        .collect()
}

#[test]
fn two_reservations_with_one_attempt_each_both_reserve_at_positions_three_and_four() {
    let directory = tempfile::tempdir().unwrap();
    let mut warehouse = Warehouse::open(
        &directory.path().join("events.redb"),
        FixedClock(1000),
        SequenceSource::new(),
    )
    .unwrap();
    warehouse.retry_attempts = 1;
    warehouse
        .store
        .append(vec![receipt(), receipt()], None)
        .unwrap();
    let results = thread::scope(|scope| {
        let run = || process_reserve_stock(command("A-1", 3), &warehouse).unwrap();
        let first = scope.spawn(run);
        let second = scope.spawn(run);
        vec![first.join().unwrap(), second.join().unwrap()]
    });
    assert!(results.contains(&StockReservation::Reserved {
        reservation_id: ReservationId("id-1".to_owned())
    }));
    assert!(results.contains(&StockReservation::Reserved {
        reservation_id: ReservationId("id-2".to_owned())
    }));
    assert_eq!(reservations(&warehouse), [3, 4]);
}

#[test]
fn receipt_from_outside_after_the_read_gives_a_second_attempt_that_reserves_at_position_three() {
    let directory = tempfile::tempdir().unwrap();
    let clock = PausingClock::new(1000);
    let warehouse = Warehouse::open(
        &directory.path().join("events.redb"),
        clock.clone(),
        SequenceSource::new(),
    )
    .unwrap();
    assert_eq!(warehouse.retry_attempts, 3);
    warehouse.store.append(vec![receipt()], None).unwrap();
    assert_eq!(
        reserve_with_records_from_outside(&warehouse, &clock, receipt, 1, 2),
        StockReservation::Reserved {
            reservation_id: ReservationId("id-1".to_owned())
        }
    );
    assert_eq!(reservations(&warehouse), [3]);
}

#[test]
fn reservation_from_outside_after_the_read_gives_a_second_attempt_that_rejects() {
    let directory = tempfile::tempdir().unwrap();
    let clock = PausingClock::new(1000);
    let warehouse = Warehouse::open(
        &directory.path().join("events.redb"),
        clock.clone(),
        SequenceSource::new(),
    )
    .unwrap();
    warehouse.store.append(vec![receipt()], None).unwrap();
    let reservation_from_outside = || Event {
        event_type: "StockReserved".to_owned(),
        payload: RESERVATION.to_vec(),
    };
    assert_eq!(
        reserve_with_records_from_outside(&warehouse, &clock, reservation_from_outside, 1, 2),
        StockReservation::Rejected(StockReservationRejection::InsufficientStock)
    );
    assert_eq!(reservations(&warehouse), [2]);
}

#[test]
fn one_attempt_and_a_receipt_from_outside_after_the_read_leave_the_command_not_processed() {
    let directory = tempfile::tempdir().unwrap();
    let clock = PausingClock::new(1000);
    let mut warehouse = Warehouse::open(
        &directory.path().join("events.redb"),
        clock.clone(),
        SequenceSource::new(),
    )
    .unwrap();
    warehouse.retry_attempts = 1;
    warehouse.store.append(vec![receipt()], None).unwrap();
    assert_eq!(
        reserve_with_records_from_outside(&warehouse, &clock, receipt, 1, 1),
        StockReservation::NotProcessed
    );
    assert_eq!(reservations(&warehouse), Vec::<u64>::new());
}

#[test]
fn receipts_from_outside_after_all_three_reads_leave_the_command_not_processed() {
    let directory = tempfile::tempdir().unwrap();
    let clock = PausingClock::new(1000);
    let warehouse = Warehouse::open(
        &directory.path().join("events.redb"),
        clock.clone(),
        SequenceSource::new(),
    )
    .unwrap();
    warehouse.store.append(vec![receipt()], None).unwrap();
    assert_eq!(
        reserve_with_records_from_outside(&warehouse, &clock, receipt, 3, 3),
        StockReservation::NotProcessed
    );
    assert_eq!(reservations(&warehouse), Vec::<u64>::new());
}
