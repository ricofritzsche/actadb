use super::context::query;
use super::tests_context::{ADJUSTMENT, ISSUE, RECEIPT};
use crate::Warehouse;
use actadb::{Commit, Event};
use providers::{FixedClock, SequenceSource};

fn assert_token_conflict(event_type: &str, payload: &[u8]) {
    let directory = tempfile::tempdir().unwrap();
    let warehouse = Warehouse::open(
        &directory.path().join("events.redb"),
        FixedClock(1000),
        SequenceSource::new(),
    )
    .unwrap();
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
fn receipt_after_query_invalidates_token() {
    assert_token_conflict("GoodsReceived", RECEIPT);
}

#[test]
fn issue_after_query_invalidates_token() {
    assert_token_conflict("GoodsIssued", ISSUE);
}

#[test]
fn adjustment_after_query_invalidates_token() {
    assert_token_conflict("StockAdjusted", ADJUSTMENT);
}
