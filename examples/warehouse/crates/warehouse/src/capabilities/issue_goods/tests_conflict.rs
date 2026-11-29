use std::thread;

use actadb::Query;
use providers::{BarrierClock, SequenceSource};

use super::tests_process::seed;
use super::{GoodsIssue, GoodsIssueRejection, IssueGoods, ReservationId, process_issue_goods};
use crate::Warehouse;

fn overlap(warehouse: &Warehouse) -> Vec<GoodsIssue> {
    thread::scope(|scope| {
        let run = || {
            process_issue_goods(
                IssueGoods {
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
fn concurrent_issues_issue_once_and_reject_once_after_retry() {
    let directory = tempfile::tempdir().unwrap();
    let warehouse = Warehouse::open(
        &directory.path().join("events.redb"),
        BarrierClock::new(2, 1000),
        SequenceSource::new(),
    )
    .unwrap();
    seed(&warehouse);
    let results = overlap(&warehouse);
    assert_eq!(results.len(), 2);
    assert_eq!(
        results
            .iter()
            .filter(|result| **result == GoodsIssue::Issued)
            .count(),
        1
    );
    assert_eq!(
        results
            .iter()
            .filter(|result| **result == GoodsIssue::Rejected(GoodsIssueRejection::AlreadyIssued))
            .count(),
        1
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
fn one_attempt_issues_once_and_leaves_the_conflicting_command_not_processed() {
    let directory = tempfile::tempdir().unwrap();
    let mut warehouse = Warehouse::open(
        &directory.path().join("events.redb"),
        BarrierClock::new(2, 1000),
        SequenceSource::new(),
    )
    .unwrap();
    warehouse.retry_attempts = 1;
    seed(&warehouse);
    let results = overlap(&warehouse);
    assert_eq!(results.len(), 2);
    assert_eq!(
        results
            .iter()
            .filter(|result| **result == GoodsIssue::Issued)
            .count(),
        1
    );
    assert_eq!(
        results
            .iter()
            .filter(|result| **result == GoodsIssue::NotProcessed)
            .count(),
        1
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
