use super::events::StockAdjusted;
use super::tests_context::{ADJUSTMENT, RECEIPT};
use super::{AdjustStock, AdjustmentReason, StockAdjustment, process_adjust_stock};
use crate::Warehouse;
use actadb::{Event, Query};
use providers::{FixedClock, SequenceSource};

pub(super) fn command(counted_quantity: u32, reason: AdjustmentReason) -> AdjustStock {
    AdjustStock {
        sku: "A-1".to_owned(),
        counted_quantity,
        reason,
    }
}

pub(super) fn receipt(warehouse: &Warehouse) {
    warehouse
        .store
        .append(
            vec![Event {
                event_type: "GoodsReceived".to_owned(),
                payload: RECEIPT.to_vec(),
            }],
            None,
        )
        .unwrap();
}

fn warehouse(directory: &tempfile::TempDir) -> Warehouse {
    Warehouse::open(
        &directory.path().join("events.redb"),
        FixedClock(1000),
        SequenceSource::new(),
    )
    .unwrap()
}

#[test]
fn count_two_stores_exact_literal_adjustment_at_position_two() {
    let directory = tempfile::tempdir().unwrap();
    let warehouse = warehouse(&directory);
    receipt(&warehouse);
    assert_eq!(
        process_adjust_stock(command(2, AdjustmentReason::Damage), &warehouse).unwrap(),
        StockAdjustment::Adjusted
    );
    let records = warehouse
        .store
        .query(&Query::event_types(["StockAdjusted"]))
        .unwrap()
        .records;
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].position, 2);
    assert_eq!(records[0].payload.len(), 68);
    assert_eq!(records[0].payload, ADJUSTMENT);
}

#[test]
fn repeated_count_is_stored_with_zero_difference() {
    let directory = tempfile::tempdir().unwrap();
    let warehouse = warehouse(&directory);
    receipt(&warehouse);
    assert_eq!(
        process_adjust_stock(command(2, AdjustmentReason::Damage), &warehouse).unwrap(),
        StockAdjustment::Adjusted
    );
    assert_eq!(
        process_adjust_stock(command(2, AdjustmentReason::Damage), &warehouse).unwrap(),
        StockAdjustment::Adjusted
    );
    let records = warehouse
        .store
        .query(&Query::event_types(["StockAdjusted"]))
        .unwrap()
        .records;
    assert_eq!(records.len(), 2);
    let event: StockAdjusted = rmp_serde::from_slice(&records[1].payload).unwrap();
    assert_eq!(event.difference, 0);
}

#[test]
fn count_four_in_empty_store_is_stored_with_difference_four() {
    let directory = tempfile::tempdir().unwrap();
    let warehouse = warehouse(&directory);
    assert_eq!(
        process_adjust_stock(command(4, AdjustmentReason::CountError), &warehouse).unwrap(),
        StockAdjustment::Adjusted
    );
    let records = warehouse
        .store
        .query(&Query::event_types(["StockAdjusted"]))
        .unwrap()
        .records;
    assert_eq!(records.len(), 1);
    let event: StockAdjusted = rmp_serde::from_slice(&records[0].payload).unwrap();
    assert_eq!(event.difference, 4);
}
