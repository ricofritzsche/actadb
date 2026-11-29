use actadb::Event;
use providers::{FixedClock, SequenceSource};

use crate::Warehouse;

use super::tests_projection::{ISSUE, RECEIPT, RESERVATION};
use super::{MovementKind, StockLedger, StockMovement, StockMovements, process_stock_ledger};

fn warehouse(directory: &tempfile::TempDir) -> Warehouse {
    Warehouse::open(
        &directory.path().join("events.redb"),
        FixedClock(1000),
        SequenceSource::new(),
    )
    .unwrap()
}

#[test]
fn empty_store_gives_no_movements_for_a1() {
    let directory = tempfile::tempdir().unwrap();
    let warehouse = warehouse(&directory);
    let query = StockLedger {
        sku: "A-1".to_owned(),
    };
    assert_eq!(
        process_stock_ledger(query, &warehouse).unwrap(),
        StockMovements {
            sku: "A-1".to_owned(),
            movements: vec![],
        }
    );
}

#[test]
fn receipt_reservation_and_issue_give_two_movements_ignoring_reservation() {
    let directory = tempfile::tempdir().unwrap();
    let warehouse = warehouse(&directory);
    let events = [
        ("GoodsReceived", RECEIPT),
        ("StockReserved", RESERVATION),
        ("GoodsIssued", ISSUE),
    ]
    .map(|(event_type, payload)| Event {
        event_type: event_type.to_owned(),
        payload: payload.to_vec(),
    });
    warehouse.store.append(events.to_vec(), None).unwrap();
    let query = StockLedger {
        sku: "A-1".to_owned(),
    };
    assert_eq!(
        process_stock_ledger(query, &warehouse).unwrap(),
        StockMovements {
            sku: "A-1".to_owned(),
            movements: vec![
                StockMovement {
                    occurred_at: 1000,
                    kind: MovementKind::Receipt,
                    change: 5,
                    balance: 5
                },
                StockMovement {
                    occurred_at: 1000,
                    kind: MovementKind::Issue,
                    change: -3,
                    balance: 2
                },
            ],
        }
    );
}
