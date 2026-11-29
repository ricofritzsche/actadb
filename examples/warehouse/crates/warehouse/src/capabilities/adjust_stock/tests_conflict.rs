use super::events::StockAdjusted;
use super::tests_context::RECEIPT;
use super::tests_process::{command, receipt};
use super::{AdjustmentReason, StockAdjustment, process_adjust_stock};
use crate::Warehouse;
use actadb::{Event, Query};
use providers::{FixedClock, PausingClock, SequenceSource};
use std::thread;

/// Runs one count of 2 and stores a receipt after each of the first `conflicts` reads.
fn count_with_receipts_from_outside(
    warehouse: &Warehouse,
    clock: &PausingClock,
    conflicts: usize,
    attempts: usize,
) -> StockAdjustment {
    thread::scope(|scope| {
        let count = scope.spawn(|| {
            process_adjust_stock(command(2, AdjustmentReason::CountError), warehouse).unwrap()
        });
        for attempt in 0..attempts {
            clock.wait_for_caller();
            if attempt < conflicts {
                let receipt = Event {
                    event_type: "GoodsReceived".to_owned(),
                    payload: RECEIPT.to_vec(),
                };
                warehouse.store.append(vec![receipt], None).unwrap();
            }
            clock.release_caller();
        }
        count.join().unwrap()
    })
}

/// Position, counted quantity and difference of every stored count.
fn adjustments(warehouse: &Warehouse) -> Vec<(u64, u32, i64)> {
    warehouse
        .store
        .query(&Query::event_types(["StockAdjusted"]))
        .unwrap()
        .records
        .iter()
        .map(|record| {
            let event: StockAdjusted = rmp_serde::from_slice(&record.payload).unwrap();
            (record.position, event.counted_quantity, event.difference)
        })
        .collect()
}

#[test]
fn two_counts_with_one_attempt_each_are_both_stored_at_positions_two_and_three() {
    let directory = tempfile::tempdir().unwrap();
    let mut warehouse = Warehouse::open(
        &directory.path().join("events.redb"),
        FixedClock(1000),
        SequenceSource::new(),
    )
    .unwrap();
    warehouse.retry_attempts = 1;
    receipt(&warehouse);
    let results = thread::scope(|scope| {
        let first = scope.spawn(|| {
            process_adjust_stock(command(2, AdjustmentReason::CountError), &warehouse).unwrap()
        });
        let second = scope.spawn(|| {
            process_adjust_stock(command(4, AdjustmentReason::CountError), &warehouse).unwrap()
        });
        (first.join().unwrap(), second.join().unwrap())
    });
    assert_eq!(
        results,
        (StockAdjustment::Adjusted, StockAdjustment::Adjusted)
    );
    let adjustments = adjustments(&warehouse);
    assert!(
        adjustments == [(2, 2, -3), (3, 4, 2)] || adjustments == [(2, 4, -1), (3, 2, -2)],
        "{adjustments:?}"
    );
}

#[test]
fn receipt_from_outside_after_the_read_gives_a_second_attempt_with_difference_minus_eight() {
    let directory = tempfile::tempdir().unwrap();
    let clock = PausingClock::new(1000);
    let warehouse = Warehouse::open(
        &directory.path().join("events.redb"),
        clock.clone(),
        SequenceSource::new(),
    )
    .unwrap();
    assert_eq!(warehouse.retry_attempts, 3);
    receipt(&warehouse);
    assert_eq!(
        count_with_receipts_from_outside(&warehouse, &clock, 1, 2),
        StockAdjustment::Adjusted
    );
    assert_eq!(adjustments(&warehouse), [(3, 2, -8)]);
}

#[test]
fn one_attempt_and_a_receipt_from_outside_after_the_read_leave_the_count_not_processed() {
    let directory = tempfile::tempdir().unwrap();
    let clock = PausingClock::new(1000);
    let mut warehouse = Warehouse::open(
        &directory.path().join("events.redb"),
        clock.clone(),
        SequenceSource::new(),
    )
    .unwrap();
    warehouse.retry_attempts = 1;
    receipt(&warehouse);
    assert_eq!(
        count_with_receipts_from_outside(&warehouse, &clock, 1, 1),
        StockAdjustment::NotProcessed
    );
    assert_eq!(adjustments(&warehouse), []);
}
