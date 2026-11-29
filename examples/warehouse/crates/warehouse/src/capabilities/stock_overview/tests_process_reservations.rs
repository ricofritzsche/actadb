use super::tests_process::receipt;
use super::tests_projection::RECEIPT;
use super::tests_projection_reservations::{ISSUE, RESERVATION};
use super::{StockLevel, StockOverview, process_stock_overview};
use crate::Warehouse;
use actadb::{Commit, Event};
use providers::{FixedClock, SequenceSource};

#[test]
fn two_receipts_and_reservation_give_ten_on_hand_three_reserved_seven_available() {
    let directory = tempfile::tempdir().unwrap();
    let warehouse = Warehouse::open(
        &directory.path().join("events.redb"),
        FixedClock(1000),
        SequenceSource::new(),
    )
    .unwrap();
    assert_eq!(
        warehouse
            .store
            .append(
                vec![
                    receipt(),
                    receipt(),
                    Event {
                        event_type: "StockReserved".to_owned(),
                        payload: RESERVATION.to_vec(),
                    }
                ],
                None
            )
            .unwrap(),
        Commit::Appended {
            first_position: 1,
            last_position: 3
        }
    );
    assert_eq!(
        process_stock_overview(StockOverview, &warehouse)
            .unwrap()
            .items,
        vec![StockLevel {
            sku: "A-1".to_owned(),
            on_hand: 10,
            reserved: 3,
            available: 7,
        }]
    );
}

#[test]
fn two_receipts_reservation_and_issue_give_seven_on_hand_zero_reserved_seven_available()
-> Result<(), Box<dyn std::error::Error>> {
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
                receipt(),
                Event {
                    event_type: "StockReserved".to_owned(),
                    payload: RESERVATION.to_vec(),
                },
                Event {
                    event_type: "GoodsIssued".to_owned(),
                    payload: ISSUE.to_vec(),
                },
            ],
            None,
        )?,
        Commit::Appended {
            first_position: 1,
            last_position: 4,
        }
    );
    assert_eq!(
        process_stock_overview(StockOverview, &warehouse)?.items,
        vec![StockLevel {
            sku: "A-1".to_owned(),
            on_hand: 7,
            reserved: 0,
            available: 7,
        }]
    );
    Ok(())
}

#[test]
fn release_restores_five_available() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("events.redb");
    let warehouse = Warehouse::open(&path, FixedClock(1000), SequenceSource::new()).unwrap();
    let events = [
        ("GoodsReceived", RECEIPT),
        ("StockReserved", RESERVATION),
        ("ReservationReleased", ISSUE),
    ]
    .map(|(event_type, payload)| Event {
        event_type: event_type.to_owned(),
        payload: payload.to_vec(),
    });
    warehouse.store.append(events.to_vec(), None).unwrap();
    let levels = process_stock_overview(StockOverview, &warehouse).unwrap();
    assert_eq!(levels.items.len(), 1);
    let item = &levels.items[0];
    assert_eq!(item.sku, "A-1");
    assert_eq!((item.on_hand, item.reserved, item.available), (5, 0, 5));
}
