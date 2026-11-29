use actadb::{Commit, Event};
use providers::{FixedClock, SequenceSource};

use crate::Warehouse;

use super::tests_projection::RECEIPT;
use super::{StockLevel, StockOverview, process_stock_overview};

pub(super) fn receipt() -> Event {
    Event {
        event_type: "GoodsReceived".to_owned(),
        payload: RECEIPT.to_vec(),
    }
}

#[test]
fn empty_store_gives_no_items() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let warehouse = Warehouse::open(
        &directory.path().join("events.redb"),
        FixedClock(1000),
        SequenceSource::new(),
    )?;
    assert!(
        process_stock_overview(StockOverview, &warehouse)?
            .items
            .is_empty()
    );
    Ok(())
}

#[test]
fn two_literal_receipts_give_a1_with_ten() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let warehouse = Warehouse::open(
        &directory.path().join("events.redb"),
        FixedClock(1000),
        SequenceSource::new(),
    )?;
    assert_eq!(
        warehouse.store.append(vec![receipt(), receipt()], None)?,
        Commit::Appended {
            first_position: 1,
            last_position: 2
        }
    );
    assert_eq!(
        process_stock_overview(StockOverview, &warehouse)?.items,
        vec![StockLevel {
            sku: "A-1".to_owned(),
            on_hand: 10,
            reserved: 0,
            available: 10,
        }]
    );
    Ok(())
}

#[test]
fn other_event_between_receipts_leaves_a1_with_ten() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let warehouse = Warehouse::open(
        &directory.path().join("events.redb"),
        FixedClock(1000),
        SequenceSource::new(),
    )?;
    assert_eq!(
        warehouse.store.append(
            vec![
                receipt(),
                Event {
                    event_type: "Other".to_owned(),
                    payload: vec![0xC0]
                },
                receipt(),
            ],
            None
        )?,
        Commit::Appended {
            first_position: 1,
            last_position: 3
        }
    );
    assert_eq!(
        process_stock_overview(StockOverview, &warehouse)?.items,
        vec![StockLevel {
            sku: "A-1".to_owned(),
            on_hand: 10,
            reserved: 0,
            available: 10,
        }]
    );
    Ok(())
}
