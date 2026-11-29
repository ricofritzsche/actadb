use std::num::NonZeroU32;

use actadb::{Commit, Event, Query};
use providers::{FixedClock, SequenceSource};

use super::tests_context::{RECEIPT, RELEASE, RESERVATION};
use super::{
    ReservationId, ReserveStock, StockReservation, StockReservationRejection, process_reserve_stock,
};
use crate::Warehouse;

pub(super) fn command(sku: &str, quantity: u32) -> ReserveStock {
    ReserveStock {
        sku: sku.to_owned(),
        quantity: NonZeroU32::new(quantity).unwrap(),
        order_ref: "SO-1".to_owned(),
    }
}

fn warehouse(directory: &tempfile::TempDir) -> Warehouse {
    Warehouse::open(
        &directory.path().join("events.redb"),
        FixedClock(1000),
        SequenceSource::new(),
    )
    .unwrap()
}

fn seed_receipt(warehouse: &Warehouse) {
    assert_eq!(
        warehouse
            .store
            .append(
                vec![Event {
                    event_type: "GoodsReceived".to_owned(),
                    payload: RECEIPT.to_vec()
                }],
                None
            )
            .unwrap(),
        Commit::Appended {
            first_position: 1,
            last_position: 1
        }
    );
}

#[test]
fn receipt_allows_three_and_stores_exact_reservation_payload_at_position_two() {
    let directory = tempfile::tempdir().unwrap();
    let warehouse = warehouse(&directory);
    seed_receipt(&warehouse);
    assert_eq!(
        process_reserve_stock(command("A-1", 3), &warehouse).unwrap(),
        StockReservation::Reserved {
            reservation_id: ReservationId("id-1".to_owned())
        }
    );
    let selection = warehouse
        .store
        .query(&Query::event_types(["StockReserved"]))
        .unwrap();
    assert_eq!(selection.records.len(), 1);
    assert_eq!(selection.records[0].position, 2);
    assert_eq!(selection.records[0].event_type, "StockReserved");
    assert_eq!(selection.records[0].payload, RESERVATION);
    assert_eq!(selection.records[0].payload.len(), 69);
}

#[test]
fn second_reservation_rejects_and_leaves_one_reservation() {
    let directory = tempfile::tempdir().unwrap();
    let warehouse = warehouse(&directory);
    seed_receipt(&warehouse);
    assert_eq!(
        process_reserve_stock(command("A-1", 3), &warehouse).unwrap(),
        StockReservation::Reserved {
            reservation_id: ReservationId("id-1".to_owned())
        }
    );
    assert_eq!(
        process_reserve_stock(command("A-1", 3), &warehouse).unwrap(),
        StockReservation::Rejected(StockReservationRejection::InsufficientStock)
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
fn empty_store_rejects_and_stores_nothing() {
    let directory = tempfile::tempdir().unwrap();
    let warehouse = warehouse(&directory);
    assert_eq!(
        process_reserve_stock(command("A-1", 3), &warehouse).unwrap(),
        StockReservation::Rejected(StockReservationRejection::InsufficientStock)
    );
    assert!(
        warehouse
            .store
            .query(&Query::event_types(["GoodsReceived", "StockReserved"]))
            .unwrap()
            .records
            .is_empty()
    );
}

#[test]
fn receipt_for_a1_does_not_cover_b2() {
    let directory = tempfile::tempdir().unwrap();
    let warehouse = warehouse(&directory);
    seed_receipt(&warehouse);
    assert_eq!(
        process_reserve_stock(command("B-2", 1), &warehouse).unwrap(),
        StockReservation::Rejected(StockReservationRejection::InsufficientStock)
    );
    assert!(
        warehouse
            .store
            .query(&Query::event_types(["StockReserved"]))
            .unwrap()
            .records
            .is_empty()
    );
}

#[test]
fn released_quantity_can_be_reserved_again_in_full() {
    let directory = tempfile::tempdir().unwrap();
    let warehouse = warehouse(&directory);
    seed_receipt(&warehouse);
    let events = [
        ("StockReserved", RESERVATION),
        ("ReservationReleased", RELEASE),
    ]
    .map(|(event_type, payload)| Event {
        event_type: event_type.to_owned(),
        payload: payload.to_vec(),
    });
    warehouse.store.append(events.to_vec(), None).unwrap();
    let command = ReserveStock {
        sku: "A-1".to_owned(),
        quantity: NonZeroU32::new(5).unwrap(),
        order_ref: "SO-2".to_owned(),
    };
    assert_eq!(
        process_reserve_stock(command, &warehouse).unwrap(),
        StockReservation::Reserved {
            reservation_id: ReservationId("id-1".to_owned())
        }
    );
}

fn seed_adjustment(warehouse: &Warehouse) {
    seed_receipt(warehouse);
    let event = Event {
        event_type: "StockAdjusted".to_owned(),
        payload: super::tests_context::ADJUSTMENT.to_vec(),
    };
    warehouse.store.append(vec![event], None).unwrap();
}

#[test]
fn adjusted_stock_rejects_three() {
    let directory = tempfile::tempdir().unwrap();
    let warehouse = warehouse(&directory);
    seed_adjustment(&warehouse);
    let result = process_reserve_stock(command("A-1", 3), &warehouse).unwrap();
    assert_eq!(
        result,
        StockReservation::Rejected(StockReservationRejection::InsufficientStock)
    );
}

#[test]
fn adjusted_stock_reserves_two() {
    let directory = tempfile::tempdir().unwrap();
    let warehouse = warehouse(&directory);
    seed_adjustment(&warehouse);
    let result = process_reserve_stock(command("A-1", 2), &warehouse).unwrap();
    assert_eq!(
        result,
        StockReservation::Reserved {
            reservation_id: ReservationId("id-1".to_owned())
        }
    );
}
