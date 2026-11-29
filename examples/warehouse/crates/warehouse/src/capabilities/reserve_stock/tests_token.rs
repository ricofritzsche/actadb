use super::context::query;
use super::tests_conflict::receipt;
use super::tests_context::{RELEASE, RESERVATION};
use crate::Warehouse;
use actadb::{Commit, Event};
use providers::{FixedClock, SequenceSource};

#[test]
fn receipt_after_capability_query_invalidates_its_token() {
    let directory = tempfile::tempdir().unwrap();
    let warehouse = Warehouse::open(
        &directory.path().join("events.redb"),
        FixedClock(1000),
        SequenceSource::new(),
    )
    .unwrap();
    let selection = warehouse.store.query(&query()).unwrap();
    warehouse.store.append(vec![receipt()], None).unwrap();
    assert_eq!(
        warehouse
            .store
            .append(vec![receipt()], Some(selection.token))
            .unwrap(),
        Commit::Conflict
    );
}

#[test]
fn reservation_after_capability_query_invalidates_its_token() {
    let directory = tempfile::tempdir().unwrap();
    let warehouse = Warehouse::open(
        &directory.path().join("events.redb"),
        FixedClock(1000),
        SequenceSource::new(),
    )
    .unwrap();
    let selection = warehouse.store.query(&query()).unwrap();
    warehouse
        .store
        .append(
            vec![Event {
                event_type: "StockReserved".to_owned(),
                payload: RESERVATION.to_vec(),
            }],
            None,
        )
        .unwrap();
    assert_eq!(
        warehouse
            .store
            .append(vec![receipt()], Some(selection.token))
            .unwrap(),
        Commit::Conflict
    );
}

#[test]
fn release_after_capability_query_invalidates_its_token() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("events.redb");
    let warehouse = Warehouse::open(&path, FixedClock(1000), SequenceSource::new()).unwrap();
    let store = &warehouse.store;
    let token = store.query(&query()).unwrap().token;
    let event = Event {
        event_type: "ReservationReleased".to_owned(),
        payload: RELEASE.to_vec(),
    };
    store.append(vec![event], None).unwrap();
    assert_eq!(
        store.append(vec![receipt()], Some(token)).unwrap(),
        Commit::Conflict
    );
}

#[test]
fn adjustment_after_capability_query_invalidates_its_token() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("events.redb");
    let warehouse = Warehouse::open(&path, FixedClock(1000), SequenceSource::new()).unwrap();
    let selection = warehouse.store.query(&query()).unwrap();
    let event = Event {
        event_type: "StockAdjusted".to_owned(),
        payload: super::tests_context::ADJUSTMENT.to_vec(),
    };
    warehouse.store.append(vec![event], None).unwrap();
    assert_eq!(
        warehouse
            .store
            .append(vec![receipt()], Some(selection.token))
            .unwrap(),
        Commit::Conflict
    );
}
