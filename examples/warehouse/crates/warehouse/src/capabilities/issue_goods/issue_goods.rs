use super::context::IssueGoodsContext;
use super::events::GoodsIssued;
use super::{GoodsIssue, GoodsIssueRejection, IssueGoods};

/// Computes a complete goods issue and its event from supplied values; performs no I/O.
pub(super) fn issue_goods(
    command: &IssueGoods,
    context: &IssueGoodsContext,
    occurred_at: i64,
) -> (GoodsIssue, Vec<GoodsIssued>) {
    match context {
        IssueGoodsContext::Open {
            sku,
            quantity,
            on_hand,
        } if i64::from(*quantity) <= *on_hand => (
            GoodsIssue::Issued,
            vec![GoodsIssued {
                reservation_id: command.reservation_id.0.clone(),
                sku: sku.clone(),
                quantity: *quantity,
                occurred_at,
            }],
        ),
        IssueGoodsContext::Open { .. } => (
            GoodsIssue::Rejected(GoodsIssueRejection::InsufficientStock),
            vec![],
        ),
        IssueGoodsContext::NotFound => (
            GoodsIssue::Rejected(GoodsIssueRejection::ReservationNotFound),
            vec![],
        ),
        IssueGoodsContext::Issued => (
            GoodsIssue::Rejected(GoodsIssueRejection::AlreadyIssued),
            vec![],
        ),
        IssueGoodsContext::Released => (
            GoodsIssue::Rejected(GoodsIssueRejection::AlreadyReleased),
            vec![],
        ),
    }
}
