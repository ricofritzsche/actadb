use super::context::query;
use super::tests_context::{RELEASE, RESERVATION};
use crate::Warehouse;
use actadb::{Commit, Event};
use providers::{FixedClock, SequenceSource};

fn assert_token_conflict(event_type: &str, payload: &[u8]) {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("events.redb");
    let warehouse = Warehouse::open(&path, FixedClock(1000), SequenceSource::new()).unwrap();
    let store = &warehouse.store;
    let selection = store.query(&query()).unwrap();
    let events = || {
        vec![Event {
            event_type: event_type.to_owned(),
            payload: payload.to_vec(),
        }]
    };
    store.append(events(), None).unwrap();
    assert_eq!(
        store.append(events(), Some(selection.token)).unwrap(),
        Commit::Conflict
    );
}

#[test]
fn reservation_after_capability_query_invalidates_its_token() {
    assert_token_conflict("StockReserved", RESERVATION);
}

#[test]
fn issue_after_capability_query_invalidates_its_token() {
    assert_token_conflict("GoodsIssued", RELEASE);
}

#[test]
fn release_after_capability_query_invalidates_its_token() {
    assert_token_conflict("ReservationReleased", RELEASE);
}
