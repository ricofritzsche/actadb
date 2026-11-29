use super::ReservationId;
use super::context::IssueGoodsContext;
use super::kept_context::KeptContext;
use super::tests_context::{ISSUE, RECEIPT, RESERVATION, record};

#[test]
fn records_of_a_second_read_are_added_to_the_first() {
    let id = ReservationId("id-1".to_owned());
    let mut kept = KeptContext::default();
    kept.add(&[
        record(1, "GoodsReceived", RECEIPT),
        record(2, "StockReserved", RESERVATION),
    ])
    .unwrap();
    assert_eq!(
        kept.context(&id),
        IssueGoodsContext::Open {
            sku: "A-1".to_owned(),
            quantity: 3,
            on_hand: 5,
        }
    );
    kept.add(&[record(3, "GoodsIssued", ISSUE)]).unwrap();
    assert_eq!(kept.context(&id), IssueGoodsContext::Issued);
}

#[test]
fn record_that_cannot_be_read_empties_the_kept_context() {
    let id = ReservationId("id-1".to_owned());
    let mut kept = KeptContext::default();
    kept.add(&[record(1, "StockReserved", RESERVATION)])
        .unwrap();
    assert!(kept.add(&[record(2, "StockReserved", &[0xC0])]).is_err());
    assert_eq!(kept.context(&id), IssueGoodsContext::NotFound);
}
