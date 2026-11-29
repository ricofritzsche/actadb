use std::thread;

use actadb::{Event, Query};
use providers::{FixedClock, PausingClock, SequenceSource};

use super::tests_context::{ISSUE, RECEIPT};
use super::tests_process::seed;
use super::{GoodsIssue, GoodsIssueRejection, IssueGoods, ReservationId, process_issue_goods};
use crate::Warehouse;

fn issue(warehouse: &Warehouse) -> GoodsIssue {
    process_issue_goods(
        IssueGoods {
            reservation_id: ReservationId("id-1".to_owned()),
        },
        warehouse,
    )
    .unwrap()
}

fn receipt_from_outside() -> Event {
    Event {
        event_type: "GoodsReceived".to_owned(),
        payload: RECEIPT.to_vec(),
    }
}

fn issue_from_outside() -> Event {
    Event {
        event_type: "GoodsIssued".to_owned(),
        payload: ISSUE.to_vec(),
    }
}

/// Issues reservation id-1 and stores `event` after each of the first `conflicts` reads.
fn issue_with_records_from_outside(
    warehouse: &Warehouse,
    clock: &PausingClock,
    event: fn() -> Event,
    conflicts: usize,
    attempts: usize,
) -> GoodsIssue {
    thread::scope(|scope| {
        let command = scope.spawn(|| issue(warehouse));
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

fn issues(warehouse: &Warehouse) -> Vec<u64> {
    warehouse
        .store
        .query(&Query::event_types(["GoodsIssued"]))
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
fn two_issues_with_one_attempt_each_issue_once_and_reject_once() {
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
        let first = scope.spawn(|| issue(&warehouse));
        let second = scope.spawn(|| issue(&warehouse));
        vec![first.join().unwrap(), second.join().unwrap()]
    });
    results.sort_by_key(|result| *result != GoodsIssue::Issued);
    assert_eq!(
        results,
        [
            GoodsIssue::Issued,
            GoodsIssue::Rejected(GoodsIssueRejection::AlreadyIssued)
        ]
    );
    assert_eq!(issues(&warehouse), [3]);
}

#[test]
fn receipt_from_outside_after_the_read_gives_a_second_attempt_that_issues_at_position_four() {
    let directory = tempfile::tempdir().unwrap();
    let (warehouse, clock) = warehouse_with_pausing_clock(&directory);
    assert_eq!(warehouse.retry_attempts, 3);
    seed(&warehouse);
    assert_eq!(
        issue_with_records_from_outside(&warehouse, &clock, receipt_from_outside, 1, 2),
        GoodsIssue::Issued
    );
    assert_eq!(issues(&warehouse), [4]);
}

#[test]
fn issue_from_outside_after_the_read_gives_a_second_attempt_that_rejects() {
    let directory = tempfile::tempdir().unwrap();
    let (warehouse, clock) = warehouse_with_pausing_clock(&directory);
    seed(&warehouse);
    assert_eq!(
        issue_with_records_from_outside(&warehouse, &clock, issue_from_outside, 1, 2),
        GoodsIssue::Rejected(GoodsIssueRejection::AlreadyIssued)
    );
    assert_eq!(issues(&warehouse), [3]);
}

#[test]
fn one_attempt_and_a_receipt_from_outside_after_the_read_leave_the_command_not_processed() {
    let directory = tempfile::tempdir().unwrap();
    let (mut warehouse, clock) = warehouse_with_pausing_clock(&directory);
    warehouse.retry_attempts = 1;
    seed(&warehouse);
    assert_eq!(
        issue_with_records_from_outside(&warehouse, &clock, receipt_from_outside, 1, 1),
        GoodsIssue::NotProcessed
    );
    assert_eq!(issues(&warehouse), Vec::<u64>::new());
}
