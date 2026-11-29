use std::num::NonZeroU32;

use actadb::Query;
use providers::{FixedClock, SequenceSource};
use serde::Deserialize;

use crate::Warehouse;

use super::{GoodsReceipt, ReceiveGoods, process_receive_goods};

#[test]
fn receipt_stores_one_record_at_position_one_with_literal_payload()
-> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let warehouse = Warehouse::open(
        &directory.path().join("events.redb"),
        FixedClock(1000),
        SequenceSource::new(),
    )?;
    let command = ReceiveGoods {
        sku: "A-1".to_owned(),
        quantity: NonZeroU32::new(5).ok_or("test quantity must be nonzero")?,
        reference: "PO-1".to_owned(),
    };

    assert!(matches!(
        process_receive_goods(command, &warehouse),
        Ok(GoodsReceipt::Received)
    ));
    let selection = warehouse
        .store
        .query(&Query::event_types(["GoodsReceived"]))?;
    assert_eq!(selection.records.len(), 1);
    let record = &selection.records[0];
    assert_eq!(record.position, 1);
    assert_eq!(record.event_type, "GoodsReceived");
    assert_eq!(
        record.payload,
        [
            0x84, 0xA3, 0x73, 0x6B, 0x75, 0xA3, 0x41, 0x2D, 0x31, 0xA8, 0x71, 0x75, 0x61, 0x6E,
            0x74, 0x69, 0x74, 0x79, 0x05, 0xA9, 0x72, 0x65, 0x66, 0x65, 0x72, 0x65, 0x6E, 0x63,
            0x65, 0xA4, 0x50, 0x4F, 0x2D, 0x31, 0xAB, 0x6F, 0x63, 0x63, 0x75, 0x72, 0x72, 0x65,
            0x64, 0x5F, 0x61, 0x74, 0xCD, 0x03, 0xE8,
        ]
    );
    Ok(())
}

#[test]
fn two_receipts_store_a1_then_b2_at_positions_one_and_two() -> Result<(), Box<dyn std::error::Error>>
{
    #[derive(Deserialize)]
    struct ReceiptSku {
        sku: String,
    }

    let directory = tempfile::tempdir()?;
    let warehouse = Warehouse::open(
        &directory.path().join("events.redb"),
        FixedClock(1000),
        SequenceSource::new(),
    )?;
    for sku in ["A-1", "B-2"] {
        let command = ReceiveGoods {
            sku: sku.to_owned(),
            quantity: NonZeroU32::new(5).ok_or("test quantity must be nonzero")?,
            reference: "PO-1".to_owned(),
        };
        assert_eq!(
            process_receive_goods(command, &warehouse)?,
            GoodsReceipt::Received
        );
    }

    let selection = warehouse
        .store
        .query(&Query::event_types(["GoodsReceived"]))?;
    assert_eq!(selection.records.len(), 2);
    assert_eq!(selection.records[0].position, 1);
    assert_eq!(selection.records[1].position, 2);
    assert_eq!(
        rmp_serde::from_slice::<ReceiptSku>(&selection.records[0].payload)?.sku,
        "A-1"
    );
    assert_eq!(
        rmp_serde::from_slice::<ReceiptSku>(&selection.records[1].payload)?.sku,
        "B-2"
    );
    Ok(())
}
