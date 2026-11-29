use axum::{Json, http::StatusCode};
use serde::Serialize;
use warehouse::capabilities::issue_goods::{GoodsIssue, GoodsIssueRejection};

#[derive(Serialize)]
pub(crate) struct GoodsIssueResponse {
    pub result: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<&'static str>,
}

/// Maps a goods issue result to HTTP values; does not calculate or store an issue.
pub(crate) fn goods_issue_response(issue: GoodsIssue) -> (StatusCode, Json<GoodsIssueResponse>) {
    let (status, result, reason) = match issue {
        GoodsIssue::Issued => (StatusCode::CREATED, "issued", None),
        GoodsIssue::Rejected(GoodsIssueRejection::ReservationNotFound) => (
            StatusCode::CONFLICT,
            "rejected",
            Some("reservation_not_found"),
        ),
        GoodsIssue::Rejected(GoodsIssueRejection::AlreadyIssued) => {
            (StatusCode::CONFLICT, "rejected", Some("already_issued"))
        }
        GoodsIssue::Rejected(GoodsIssueRejection::InsufficientStock) => {
            (StatusCode::CONFLICT, "rejected", Some("insufficient_stock"))
        }
        GoodsIssue::NotProcessed => (StatusCode::SERVICE_UNAVAILABLE, "not_processed", None),
        GoodsIssue::Rejected(GoodsIssueRejection::AlreadyReleased) => {
            (StatusCode::CONFLICT, "rejected", Some("already_released"))
        }
    };
    (status, Json(GoodsIssueResponse { result, reason }))
}
