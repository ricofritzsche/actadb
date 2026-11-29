use actadb::EventRecord;

use super::kept_projection::KeptProjection;
use super::{StockLevel, StockLevels, StockOverviewError};

pub(super) const RECEIPT: &[u8] = &[
    0x84, 0xA3, 0x73, 0x6B, 0x75, 0xA3, 0x41, 0x2D, 0x31, 0xA8, 0x71, 0x75, 0x61, 0x6E, 0x74, 0x69,
    0x74, 0x79, 0x05, 0xA9, 0x72, 0x65, 0x66, 0x65, 0x72, 0x65, 0x6E, 0x63, 0x65, 0xA4, 0x50, 0x4F,
    0x2D, 0x31, 0xAB, 0x6F, 0x63, 0x63, 0x75, 0x72, 0x72, 0x65, 0x64, 0x5F, 0x61, 0x74, 0xCD, 0x03,
    0xE8,
];

const A1_FIVE: &[u8] = &[
    0x82, 0xA3, 0x73, 0x6B, 0x75, 0xA3, 0x41, 0x2D, 0x31, 0xA8, 0x71, 0x75, 0x61, 0x6E, 0x74, 0x69,
    0x74, 0x79, 0x05,
];
const B2_THREE: &[u8] = &[
    0x82, 0xA3, 0x73, 0x6B, 0x75, 0xA3, 0x42, 0x2D, 0x32, 0xA8, 0x71, 0x75, 0x61, 0x6E, 0x74, 0x69,
    0x74, 0x79, 0x03,
];
const A1_TWO: &[u8] = &[
    0x82, 0xA3, 0x73, 0x6B, 0x75, 0xA3, 0x41, 0x2D, 0x31, 0xA8, 0x71, 0x75, 0x61, 0x6E, 0x74, 0x69,
    0x74, 0x79, 0x02,
];

pub(super) fn record(position: u64, event_type: &str, payload: &[u8]) -> EventRecord {
    EventRecord {
        position,
        recorded_at: 1000,
        event_type: event_type.to_owned(),
        payload: payload.to_vec(),
    }
}

/// The stock levels after one read of all records.
pub(super) fn fold(records: &[EventRecord]) -> Result<StockLevels, StockOverviewError> {
    let mut kept = KeptProjection::default();
    kept.add(records)?;
    Ok(kept.levels())
}

#[test]
fn no_records_give_no_items() -> Result<(), StockOverviewError> {
    assert!(fold(&[])?.items.is_empty());
    Ok(())
}

#[test]
fn receipts_sum_a1_to_seven_and_b2_to_three() -> Result<(), StockOverviewError> {
    let records = [
        record(1, "GoodsReceived", A1_FIVE),
        record(2, "GoodsReceived", B2_THREE),
        record(3, "GoodsReceived", A1_TWO),
    ];
    assert_eq!(
        fold(&records)?.items,
        vec![
            StockLevel {
                sku: "A-1".to_owned(),
                on_hand: 7,
                reserved: 0,
                available: 7,
            },
            StockLevel {
                sku: "B-2".to_owned(),
                on_hand: 3,
                reserved: 0,
                available: 3,
            },
        ]
    );
    Ok(())
}

#[test]
fn b2_before_a1_still_returns_a1_first() -> Result<(), StockOverviewError> {
    let records = [
        record(1, "GoodsReceived", B2_THREE),
        record(2, "GoodsReceived", A1_FIVE),
    ];
    assert_eq!(
        fold(&records)?.items,
        vec![
            StockLevel {
                sku: "A-1".to_owned(),
                on_hand: 5,
                reserved: 0,
                available: 5,
            },
            StockLevel {
                sku: "B-2".to_owned(),
                on_hand: 3,
                reserved: 0,
                available: 3,
            },
        ]
    );
    Ok(())
}

#[test]
fn full_literal_receipt_gives_a1_with_five_ignoring_unused_fields() -> Result<(), StockOverviewError>
{
    let records = [record(1, "GoodsReceived", RECEIPT)];
    assert_eq!(
        fold(&records)?.items,
        vec![StockLevel {
            sku: "A-1".to_owned(),
            on_hand: 5,
            reserved: 0,
            available: 5,
        }]
    );
    Ok(())
}

#[test]
fn nil_payload_reports_the_record_position() {
    let records = [record(7, "GoodsReceived", &[0xC0])];
    assert!(matches!(
        fold(&records),
        Err(StockOverviewError::Payload { position: 7, .. })
    ));
}

#[test]
fn unexpected_event_type_reports_position_and_type() {
    let records = [record(9, "X", &[0xC0])];
    assert!(
        matches!(fold(&records), Err(StockOverviewError::UnexpectedEventType { position: 9, event_type }) if event_type == "X")
    );
}
