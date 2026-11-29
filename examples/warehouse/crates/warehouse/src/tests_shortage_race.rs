use crate::Warehouse;
use crate::capabilities::{adjust_stock, issue_goods};
use actadb::{Event, Query};
use providers::{BarrierClock, SequenceSource};
use serde::Deserialize;
use std::thread;

const RECEIPT: &[u8] = &[
    0x84, 0xA3, 0x73, 0x6B, 0x75, 0xA3, 0x41, 0x2D, 0x31, 0xA8, 0x71, 0x75, 0x61, 0x6E, 0x74, 0x69,
    0x74, 0x79, 0x05, 0xA9, 0x72, 0x65, 0x66, 0x65, 0x72, 0x65, 0x6E, 0x63, 0x65, 0xA4, 0x50, 0x4F,
    0x2D, 0x31, 0xAB, 0x6F, 0x63, 0x63, 0x75, 0x72, 0x72, 0x65, 0x64, 0x5F, 0x61, 0x74, 0xCD, 0x03,
    0xE8,
];
const RESERVATION: &[u8] = &[
    0x85, 0xAE, 0x72, 0x65, 0x73, 0x65, 0x72, 0x76, 0x61, 0x74, 0x69, 0x6F, 0x6E, 0x5F, 0x69, 0x64,
    0xA4, 0x69, 0x64, 0x2D, 0x31, 0xA3, 0x73, 0x6B, 0x75, 0xA3, 0x41, 0x2D, 0x31, 0xA8, 0x71, 0x75,
    0x61, 0x6E, 0x74, 0x69, 0x74, 0x79, 0x03, 0xA9, 0x6F, 0x72, 0x64, 0x65, 0x72, 0x5F, 0x72, 0x65,
    0x66, 0xA4, 0x53, 0x4F, 0x2D, 0x31, 0xAB, 0x6F, 0x63, 0x63, 0x75, 0x72, 0x72, 0x65, 0x64, 0x5F,
    0x61, 0x74, 0xCD, 0x03, 0xE8,
];

#[test]
fn issue_and_adjustment_preserve_nonnegative_on_hand_in_either_order() {
    #[derive(Deserialize)]
    struct StockAdjusted {
        counted_quantity: u32,
        difference: i64,
    }

    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("events.redb");
    let warehouse =
        Warehouse::open(&path, BarrierClock::new(2, 1000), SequenceSource::new()).unwrap();
    let events = [("GoodsReceived", RECEIPT), ("StockReserved", RESERVATION)].map(
        |(event_type, payload)| Event {
            event_type: event_type.to_owned(),
            payload: payload.to_vec(),
        },
    );
    warehouse.store.append(events.to_vec(), None).unwrap();
    let (issue, adjustment) = thread::scope(|scope| {
        let issue = scope.spawn(|| {
            issue_goods::process_issue_goods(
                issue_goods::IssueGoods {
                    reservation_id: issue_goods::ReservationId("id-1".to_owned()),
                },
                &warehouse,
            )
            .unwrap()
        });
        let adjustment = scope.spawn(|| {
            adjust_stock::process_adjust_stock(
                adjust_stock::AdjustStock {
                    sku: "A-1".to_owned(),
                    counted_quantity: 2,
                    reason: adjust_stock::AdjustmentReason::Damage,
                },
                &warehouse,
            )
            .unwrap()
        });
        (issue.join().unwrap(), adjustment.join().unwrap())
    });
    let records = warehouse
        .store
        .query(&Query::event_types(["GoodsIssued", "StockAdjusted"]))
        .unwrap()
        .records;
    match (issue, adjustment) {
        (issue_goods::GoodsIssue::Issued, adjust_stock::StockAdjustment::Adjusted) => {
            assert_eq!(records.len(), 2);
            assert_eq!(records[0].position, 3);
            assert_eq!(records[0].event_type, "GoodsIssued");
            assert_eq!(records[1].position, 4);
            assert_eq!(records[1].event_type, "StockAdjusted");
            let event: StockAdjusted = rmp_serde::from_slice(&records[1].payload).unwrap();
            assert_eq!(event.counted_quantity, 2);
            assert_eq!(event.difference, 0);
        }
        (
            issue_goods::GoodsIssue::Rejected(issue_goods::GoodsIssueRejection::InsufficientStock),
            adjust_stock::StockAdjustment::Adjusted,
        ) => {
            assert_eq!(records.len(), 1);
            assert_eq!(records[0].position, 3);
            assert_eq!(records[0].event_type, "StockAdjusted");
            let event: StockAdjusted = rmp_serde::from_slice(&records[0].payload).unwrap();
            assert_eq!(event.counted_quantity, 2);
            assert_eq!(event.difference, -3);
        }
        results => panic!("unexpected issue/adjustment results: {results:?}"),
    }
}
