use super::tests_projection::{RECEIPT, record};
use super::{StockLevel, projection::fold};

pub(super) const RESERVATION: &[u8] = &[
    0x85, 0xAE, 0x72, 0x65, 0x73, 0x65, 0x72, 0x76, 0x61, 0x74, 0x69, 0x6F, 0x6E, 0x5F, 0x69, 0x64,
    0xA4, 0x69, 0x64, 0x2D, 0x31, 0xA3, 0x73, 0x6B, 0x75, 0xA3, 0x41, 0x2D, 0x31, 0xA8, 0x71, 0x75,
    0x61, 0x6E, 0x74, 0x69, 0x74, 0x79, 0x03, 0xA9, 0x6F, 0x72, 0x64, 0x65, 0x72, 0x5F, 0x72, 0x65,
    0x66, 0xA4, 0x53, 0x4F, 0x2D, 0x31, 0xAB, 0x6F, 0x63, 0x63, 0x75, 0x72, 0x72, 0x65, 0x64, 0x5F,
    0x61, 0x74, 0xCD, 0x03, 0xE8,
];
pub(super) const ISSUE: &[u8] = &[
    0x84, 0xAE, 0x72, 0x65, 0x73, 0x65, 0x72, 0x76, 0x61, 0x74, 0x69, 0x6F, 0x6E, 0x5F, 0x69, 0x64,
    0xA4, 0x69, 0x64, 0x2D, 0x31, 0xA3, 0x73, 0x6B, 0x75, 0xA3, 0x41, 0x2D, 0x31, 0xA8, 0x71, 0x75,
    0x61, 0x6E, 0x74, 0x69, 0x74, 0x79, 0x03, 0xAB, 0x6F, 0x63, 0x63, 0x75, 0x72, 0x72, 0x65, 0x64,
    0x5F, 0x61, 0x74, 0xCD, 0x03, 0xE8,
];

#[test]
fn receipt_and_reservation_give_five_on_hand_three_reserved_two_available() {
    let records = [
        record(1, "GoodsReceived", RECEIPT),
        record(2, "StockReserved", RESERVATION),
    ];
    assert_eq!(
        fold(&records).unwrap().items,
        vec![StockLevel {
            sku: "A-1".to_owned(),
            on_hand: 5,
            reserved: 3,
            available: 2,
        }]
    );
}

#[test]
fn reservation_alone_gives_zero_on_hand_three_reserved_zero_available() {
    let records = [record(1, "StockReserved", RESERVATION)];
    assert_eq!(
        fold(&records).unwrap().items,
        vec![StockLevel {
            sku: "A-1".to_owned(),
            on_hand: 0,
            reserved: 3,
            available: 0,
        }]
    );
}

#[test]
fn receipt_reservation_and_issue_give_two_on_hand_zero_reserved_two_available() {
    let records = [
        record(1, "GoodsReceived", RECEIPT),
        record(2, "StockReserved", RESERVATION),
        record(3, "GoodsIssued", ISSUE),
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
fn release_restores_five_available() {
    let records = [
        record(1, "GoodsReceived", RECEIPT),
        record(2, "StockReserved", RESERVATION),
        record(3, "ReservationReleased", ISSUE),
    ];
    let items = fold(&records).unwrap().items;
    assert_eq!(items.len(), 1);
    let item = &items[0];
    assert_eq!(item.sku, "A-1");
    assert_eq!((item.on_hand, item.reserved, item.available), (5, 0, 5));
}
