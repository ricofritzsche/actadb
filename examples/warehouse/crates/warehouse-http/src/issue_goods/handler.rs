use std::sync::Arc;

use axum::{
    Json,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use warehouse::{
    Warehouse,
    capabilities::issue_goods::{IssueGoods, ReservationId, process_issue_goods},
};

use super::{request::IssueGoodsRequest, response::goods_issue_response};

/// Translates a goods issue request and result to HTTP; does not apply reservation rules.
pub(crate) async fn issue_goods(
    State(warehouse): State<Arc<Warehouse>>,
    Json(request): Json<IssueGoodsRequest>,
) -> Response {
    let command = IssueGoods {
        reservation_id: ReservationId(request.reservation_id),
    };
    match tokio::task::spawn_blocking(move || process_issue_goods(command, &warehouse)).await {
        Ok(Ok(issue)) => goods_issue_response(issue).into_response(),
        Ok(Err(error)) => {
            eprintln!("issue_goods_failed error={error}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
        Err(error) => {
            eprintln!("issue_goods_failed error={error}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}
