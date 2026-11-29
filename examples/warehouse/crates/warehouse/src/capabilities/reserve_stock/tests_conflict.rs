use std::thread;

use actadb::{Event, Query};
use providers::{BarrierClock, SequenceSource};

use super::tests_context::RECEIPT;
use super::tests_process::command;
use super::{ReservationId, StockReservation, StockReservationRejection, process_reserve_stock};
use crate::Warehouse;

pub(super) fn receipt() -> Event {
    Event {
        event_type: "GoodsReceived".to_owned(),
        payload: RECEIPT.to_vec(),
    }
}

fn overlap(warehouse: &Warehouse) -> Vec<StockReservation> {
    thread::scope(|scope| {
        let run = || process_reserve_stock(command("A-1", 3), warehouse).unwrap();
        let first = scope.spawn(run);
        let second = scope.spawn(run);
        vec![first.join().unwrap(), second.join().unwrap()]
    })
}

#[test]
fn two_receipts_allow_both_reservations_with_original_ids_at_positions_three_and_four() {
    let directory = tempfile::tempdir().unwrap();
    let warehouse = Warehouse::open(
        &directory.path().join("events.redb"),
        BarrierClock::new(2, 1000),
        SequenceSource::new(),
    )
    .unwrap();
    assert_eq!(warehouse.retry_attempts, 3);
    warehouse
        .store
        .append(vec![receipt(), receipt()], None)
        .unwrap();
    let results = overlap(&warehouse);
    assert!(results.contains(&StockReservation::Reserved {
        reservation_id: ReservationId("id-1".to_owned())
    }));
    assert!(results.contains(&StockReservation::Reserved {
        reservation_id: ReservationId("id-2".to_owned())
    }));
    let selection = warehouse
        .store
        .query(&Query::event_types(["StockReserved"]))
        .unwrap();
    assert_eq!(selection.records.len(), 2);
    assert_eq!(selection.records[0].position, 3);
    assert_eq!(selection.records[1].position, 4);
}

#[test]
fn one_receipt_allows_one_reservation_and_rejects_the_other_after_retry() {
    let directory = tempfile::tempdir().unwrap();
    let warehouse = Warehouse::open(
        &directory.path().join("events.redb"),
        BarrierClock::new(2, 1000),
        SequenceSource::new(),
    )
    .unwrap();
    warehouse.store.append(vec![receipt()], None).unwrap();
    let results = overlap(&warehouse);
    assert_eq!(
        results
            .iter()
            .filter(|result| matches!(result, StockReservation::Reserved { .. }))
            .count(),
        1
    );
    assert_eq!(
        results
            .iter()
            .filter(|result| **result
                == StockReservation::Rejected(StockReservationRejection::InsufficientStock))
            .count(),
        1
    );
    assert_eq!(
        warehouse
            .store
            .query(&Query::event_types(["StockReserved"]))
            .unwrap()
            .records
            .len(),
        1
    );
}

#[test]
fn one_attempt_leaves_one_reserved_and_one_not_processed() {
    let directory = tempfile::tempdir().unwrap();
    let mut warehouse = Warehouse::open(
        &directory.path().join("events.redb"),
        BarrierClock::new(2, 1000),
        SequenceSource::new(),
    )
    .unwrap();
    warehouse.retry_attempts = 1;
    warehouse
        .store
        .append(vec![receipt(), receipt()], None)
        .unwrap();
    let results = overlap(&warehouse);
    assert_eq!(
        results
            .iter()
            .filter(|result| matches!(result, StockReservation::Reserved { .. }))
            .count(),
        1
    );
    assert_eq!(
        results
            .iter()
            .filter(|result| **result == StockReservation::NotProcessed)
            .count(),
        1
    );
    assert_eq!(
        warehouse
            .store
            .query(&Query::event_types(["StockReserved"]))
            .unwrap()
            .records
            .len(),
        1
    );
}
