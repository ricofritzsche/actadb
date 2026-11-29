use super::StockLevel;
use super::kept_projection::KeptProjection;
use super::tests_projection::{RECEIPT, record};

#[test]
fn records_of_a_second_read_are_added_to_the_first() {
    let mut kept = KeptProjection::default();
    kept.add(&[record(1, "GoodsReceived", RECEIPT)]).unwrap();
    assert_eq!(
        kept.levels().items,
        vec![StockLevel {
            sku: "A-1".to_owned(),
            on_hand: 5,
            reserved: 0,
            available: 5,
        }]
    );
    kept.add(&[record(2, "GoodsReceived", RECEIPT)]).unwrap();
    assert_eq!(
        kept.levels().items,
        vec![StockLevel {
            sku: "A-1".to_owned(),
            on_hand: 10,
            reserved: 0,
            available: 10,
        }]
    );
}

#[test]
fn record_that_cannot_be_read_empties_the_kept_projection() {
    let mut kept = KeptProjection::default();
    kept.add(&[record(1, "GoodsReceived", RECEIPT)]).unwrap();
    assert!(kept.add(&[record(2, "GoodsReceived", &[0xC0])]).is_err());
    assert!(kept.levels().items.is_empty());
}
