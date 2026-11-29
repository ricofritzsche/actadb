use super::context::IssueGoodsContext;
use super::issue_goods::issue_goods;
use super::{GoodsIssue, GoodsIssueRejection, IssueGoods, ReservationId};

fn command() -> IssueGoods {
    IssueGoods {
        reservation_id: ReservationId("id-1".to_owned()),
    }
}

#[test]
fn open_reservation_issues_the_whole_quantity_with_one_complete_event() {
    let (result, events) = issue_goods(
        &command(),
        &IssueGoodsContext::Open {
            sku: "A-1".to_owned(),
            quantity: 3,
            on_hand: 5,
        },
        1000,
    );
    assert_eq!(result, GoodsIssue::Issued);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].reservation_id, "id-1");
    assert_eq!(events[0].sku, "A-1");
    assert_eq!(events[0].quantity, 3);
    assert_eq!(events[0].occurred_at, 1000);
}

#[test]
fn missing_reservation_is_rejected_without_events() {
    let (result, events) = issue_goods(&command(), &IssueGoodsContext::NotFound, 1000);
    assert_eq!(
        result,
        GoodsIssue::Rejected(GoodsIssueRejection::ReservationNotFound)
    );
    assert!(events.is_empty());
}

#[test]
fn issued_reservation_is_rejected_without_events() {
    let (result, events) = issue_goods(&command(), &IssueGoodsContext::Issued, 1000);
    assert_eq!(
        result,
        GoodsIssue::Rejected(GoodsIssueRejection::AlreadyIssued)
    );
    assert!(events.is_empty());
}

#[test]
fn released_reservation_is_rejected_without_events() {
    let (result, events) = issue_goods(&command(), &IssueGoodsContext::Released, 1000);
    assert_eq!(
        result,
        GoodsIssue::Rejected(GoodsIssueRejection::AlreadyReleased)
    );
    assert!(events.is_empty());
}

#[test]
fn exactly_enough_on_hand_issues_one_event() {
    let context = IssueGoodsContext::Open {
        sku: "A-1".to_owned(),
        quantity: 3,
        on_hand: 3,
    };
    let (result, events) = issue_goods(&command(), &context, 1000);
    assert_eq!(result, GoodsIssue::Issued);
    assert_eq!(events.len(), 1);
}

#[test]
fn shortage_rejects_without_events() {
    let context = IssueGoodsContext::Open {
        sku: "A-1".to_owned(),
        quantity: 3,
        on_hand: 2,
    };
    let (result, events) = issue_goods(&command(), &context, 1000);
    assert_eq!(
        result,
        GoodsIssue::Rejected(GoodsIssueRejection::InsufficientStock)
    );
    assert!(events.is_empty());
}
