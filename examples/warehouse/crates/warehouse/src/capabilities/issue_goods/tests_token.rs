use super::context::query;
use super::tests_context::{ISSUE, RESERVATION};
use crate::Warehouse;
use actadb::{Commit, Event};
use providers::{FixedClock, SequenceSource};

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
            .append(
                vec![Event {
                    event_type: "GoodsIssued".to_owned(),
                    payload: ISSUE.to_vec(),
                }],
                Some(selection.token)
            )
            .unwrap(),
        Commit::Conflict
    );
}

#[test]
fn issue_after_capability_query_invalidates_its_token() {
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
                event_type: "GoodsIssued".to_owned(),
                payload: ISSUE.to_vec(),
            }],
            None,
        )
        .unwrap();
    assert_eq!(
        warehouse
            .store
            .append(
                vec![Event {
                    event_type: "GoodsIssued".to_owned(),
                    payload: ISSUE.to_vec(),
                }],
                Some(selection.token)
            )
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
    let selection = store.query(&query()).unwrap();
    let release = || {
        vec![Event {
            event_type: "ReservationReleased".to_owned(),
            payload: ISSUE.to_vec(),
        }]
    };
    store.append(release(), None).unwrap();
    assert_eq!(
        store.append(release(), Some(selection.token)).unwrap(),
        Commit::Conflict
    );
}

fn assert_stock_token_conflict(event_type: &str, payload: &[u8]) {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("events.redb");
    let warehouse = Warehouse::open(&path, FixedClock(1000), SequenceSource::new()).unwrap();
    let selection = warehouse.store.query(&query()).unwrap();
    let events = || {
        vec![Event {
            event_type: event_type.to_owned(),
            payload: payload.to_vec(),
        }]
    };
    warehouse.store.append(events(), None).unwrap();
    assert_eq!(
        warehouse
            .store
            .append(events(), Some(selection.token))
            .unwrap(),
        Commit::Conflict
    );
}

#[test]
fn receipt_after_capability_query_invalidates_its_token() {
    assert_stock_token_conflict("GoodsReceived", super::tests_context::RECEIPT);
}

#[test]
fn adjustment_after_capability_query_invalidates_its_token() {
    assert_stock_token_conflict("StockAdjusted", super::tests_context::ADJUSTMENT);
}
