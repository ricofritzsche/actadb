use super::kept_context::KeptContext;
use super::tests_context::{ISSUE, RECEIPT, record};

#[test]
fn records_of_a_second_read_are_added_to_the_first() {
    let mut kept = KeptContext::default();
    kept.add(&[record(1, "GoodsReceived", RECEIPT)]).unwrap();
    assert_eq!(kept.context("A-1").on_hand, 5);
    kept.add(&[record(2, "GoodsIssued", ISSUE)]).unwrap();
    assert_eq!(kept.context("A-1").on_hand, 2);
}

#[test]
fn record_that_cannot_be_read_empties_the_kept_context() {
    let mut kept = KeptContext::default();
    kept.add(&[record(1, "GoodsReceived", RECEIPT)]).unwrap();
    let records = [
        record(2, "GoodsReceived", RECEIPT),
        record(3, "GoodsReceived", &[0xC0]),
    ];
    assert!(kept.add(&records).is_err());
    assert_eq!(kept.context("A-1").on_hand, 0);
}
