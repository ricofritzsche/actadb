use super::events::StockAdjusted;
use super::tests_process::{command, receipt};
use super::{AdjustmentReason, StockAdjustment, process_adjust_stock};
use crate::Warehouse;
use actadb::Query;
use providers::{BarrierClock, SequenceSource};
use std::thread;

fn overlap(warehouse: &Warehouse) -> (StockAdjustment, StockAdjustment) {
    thread::scope(|scope| {
        let first = scope.spawn(|| {
            process_adjust_stock(command(2, AdjustmentReason::CountError), warehouse).unwrap()
        });
        let second = scope.spawn(|| {
            process_adjust_stock(command(4, AdjustmentReason::CountError), warehouse).unwrap()
        });
        (first.join().unwrap(), second.join().unwrap())
    })
}

#[test]
fn overlapping_counts_retry_with_new_difference_at_positions_two_and_three() {
    let directory = tempfile::tempdir().unwrap();
    let warehouse = Warehouse::open(
        &directory.path().join("events.redb"),
        BarrierClock::new(2, 1000),
        SequenceSource::new(),
    )
    .unwrap();
    receipt(&warehouse);
    assert_eq!(
        overlap(&warehouse),
        (StockAdjustment::Adjusted, StockAdjustment::Adjusted)
    );
    let records = warehouse
        .store
        .query(&Query::event_types(["StockAdjusted"]))
        .unwrap()
        .records;
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].position, 2);
    assert_eq!(records[1].position, 3);
    let first: StockAdjusted = rmp_serde::from_slice(&records[0].payload).unwrap();
    let second: StockAdjusted = rmp_serde::from_slice(&records[1].payload).unwrap();
    assert!(matches!(
        (
            first.counted_quantity,
            first.difference,
            second.counted_quantity,
            second.difference
        ),
        (2, -3, 4, 2) | (4, -1, 2, -2)
    ));
}

#[test]
fn one_attempt_stores_one_count_and_returns_one_not_processed() {
    let directory = tempfile::tempdir().unwrap();
    let mut warehouse = Warehouse::open(
        &directory.path().join("events.redb"),
        BarrierClock::new(2, 1000),
        SequenceSource::new(),
    )
    .unwrap();
    warehouse.retry_attempts = 1;
    receipt(&warehouse);
    assert!(matches!(
        overlap(&warehouse),
        (StockAdjustment::Adjusted, StockAdjustment::NotProcessed)
            | (StockAdjustment::NotProcessed, StockAdjustment::Adjusted)
    ));
    let records = warehouse
        .store
        .query(&Query::event_types(["StockAdjusted"]))
        .unwrap()
        .records;
    assert_eq!(records.len(), 1);
}
