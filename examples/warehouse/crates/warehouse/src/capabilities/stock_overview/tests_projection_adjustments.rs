use super::tests_projection::{RECEIPT, record};
use super::tests_projection_reservations::RESERVATION;
use super::{StockLevel, projection::fold};

const ADJUSTMENT: &[u8] = &[
    0x85, 0xA3, 0x73, 0x6B, 0x75, 0xA3, 0x41, 0x2D, 0x31, 0xB0, 0x63, 0x6F, 0x75, 0x6E, 0x74, 0x65,
    0x64, 0x5F, 0x71, 0x75, 0x61, 0x6E, 0x74, 0x69, 0x74, 0x79, 0x02, 0xAA, 0x64, 0x69, 0x66, 0x66,
    0x65, 0x72, 0x65, 0x6E, 0x63, 0x65, 0xFD, 0xA6, 0x72, 0x65, 0x61, 0x73, 0x6F, 0x6E, 0xA6, 0x64,
    0x61, 0x6D, 0x61, 0x67, 0x65, 0xAB, 0x6F, 0x63, 0x63, 0x75, 0x72, 0x72, 0x65, 0x64, 0x5F, 0x61,
    0x74, 0xCD, 0x03, 0xE8,
];

#[test]
fn receipt_and_adjustment_give_two_on_hand_and_available() {
    let records = [
        record(1, "GoodsReceived", RECEIPT),
        record(2, "StockAdjusted", ADJUSTMENT),
    ];
    assert_eq!(
        fold(&records).unwrap().items,
        vec![StockLevel {
            sku: "A-1".to_owned(),
            on_hand: 2,
            reserved: 0,
            available: 2,
        }]
    );
}

#[test]
fn adjustment_below_reserved_leaves_zero_available() {
    let records = [
        record(1, "GoodsReceived", RECEIPT),
        record(2, "StockReserved", RESERVATION),
        record(3, "StockAdjusted", ADJUSTMENT),
    ];
    assert_eq!(
        fold(&records).unwrap().items,
        vec![StockLevel {
            sku: "A-1".to_owned(),
            on_hand: 2,
            reserved: 3,
            available: 0,
        }]
    );
}
