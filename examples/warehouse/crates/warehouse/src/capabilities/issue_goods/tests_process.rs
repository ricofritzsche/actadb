use actadb::{Commit, Event, Query};
use providers::{FixedClock, SequenceSource};

use super::tests_context::{ISSUE, RECEIPT, RESERVATION};
use super::{GoodsIssue, GoodsIssueRejection, IssueGoods, ReservationId, process_issue_goods};
use crate::Warehouse;

fn command(reservation_id: &str) -> IssueGoods {
    IssueGoods {
        reservation_id: ReservationId(reservation_id.to_owned()),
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

pub(super) fn seed(warehouse: &Warehouse) {
    assert_eq!(
        warehouse
            .store
            .append(
                vec![
                    Event {
                        event_type: "GoodsReceived".to_owned(),
                        payload: RECEIPT.to_vec(),
                    },
                    Event {
                        event_type: "StockReserved".to_owned(),
                        payload: RESERVATION.to_vec(),
                    },
                ],
                None,
            )
            .unwrap(),
        Commit::Appended {
            first_position: 1,
            last_position: 2,
        }
    );
}

#[test]
fn open_reservation_stores_exact_issue_payload_at_position_three() {
    let directory = tempfile::tempdir().unwrap();
    let warehouse = warehouse(&directory);
    seed(&warehouse);
    assert_eq!(
        process_issue_goods(command("id-1"), &warehouse).unwrap(),
        GoodsIssue::Issued
    );
    let selection = warehouse
        .store
        .query(&Query::event_types(["GoodsIssued"]))
        .unwrap();
    assert_eq!(selection.records.len(), 1);
    assert_eq!(selection.records[0].position, 3);
    assert_eq!(selection.records[0].event_type, "GoodsIssued");
    assert_eq!(selection.records[0].payload, ISSUE);
    assert_eq!(selection.records[0].payload.len(), 54);
}

#[test]
fn repeated_issue_is_rejected_and_leaves_exactly_one_issue() {
    let directory = tempfile::tempdir().unwrap();
    let warehouse = warehouse(&directory);
    seed(&warehouse);
    assert_eq!(
        process_issue_goods(command("id-1"), &warehouse).unwrap(),
        GoodsIssue::Issued
    );
    assert_eq!(
        process_issue_goods(command("id-1"), &warehouse).unwrap(),
        GoodsIssue::Rejected(GoodsIssueRejection::AlreadyIssued)
    );
    assert_eq!(
        warehouse
            .store
            .query(&Query::event_types(["GoodsIssued"]))
            .unwrap()
            .records
            .len(),
        1
    );
}

#[test]
fn unknown_reservation_is_rejected_without_storing_an_issue() {
    let directory = tempfile::tempdir().unwrap();
    let warehouse = warehouse(&directory);
    seed(&warehouse);
    assert_eq!(
        process_issue_goods(command("id-9"), &warehouse).unwrap(),
        GoodsIssue::Rejected(GoodsIssueRejection::ReservationNotFound)
    );
    assert!(
        warehouse
            .store
            .query(&Query::event_types(["GoodsIssued"]))
            .unwrap()
            .records
            .is_empty()
    );
}

#[test]
fn released_reservation_is_rejected_without_storing_an_issue() {
    let directory = tempfile::tempdir().unwrap();
    let warehouse = warehouse(&directory);
    seed(&warehouse);
    warehouse
        .store
        .append(
            vec![Event {
                event_type: "ReservationReleased".to_owned(),
                payload: ISSUE.to_vec(),
            }],
            None,
        )
        .unwrap();
    assert_eq!(
        process_issue_goods(command("id-1"), &warehouse).unwrap(),
        GoodsIssue::Rejected(GoodsIssueRejection::AlreadyReleased)
    );
    assert!(
        warehouse
            .store
            .query(&Query::event_types(["GoodsIssued"]))
            .unwrap()
            .records
            .is_empty()
    );
}

#[test]
fn adjustment_shortage_rejects_and_stores_no_issue() {
    let directory = tempfile::tempdir().unwrap();
    let warehouse = warehouse(&directory);
    seed(&warehouse);
    let event = Event {
        event_type: "StockAdjusted".to_owned(),
        payload: super::tests_context::ADJUSTMENT.to_vec(),
    };
    warehouse.store.append(vec![event], None).unwrap();
    let result = process_issue_goods(command("id-1"), &warehouse).unwrap();
    assert_eq!(
        result,
        GoodsIssue::Rejected(GoodsIssueRejection::InsufficientStock)
    );
    let records = warehouse
        .store
        .query(&Query::event_types(["GoodsIssued"]))
        .unwrap()
        .records;
    assert!(records.is_empty());
}
