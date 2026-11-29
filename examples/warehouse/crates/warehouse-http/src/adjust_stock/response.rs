use axum::{Json, http::StatusCode};
use serde::Serialize;
use warehouse::capabilities::adjust_stock::StockAdjustment;

#[derive(Serialize)]
pub(crate) struct StockAdjustmentResponse {
    pub result: &'static str,
}

/// Maps a stock adjustment to HTTP values; does not calculate or store a count.
pub(crate) fn stock_adjustment_response(
    adjustment: StockAdjustment,
) -> (StatusCode, Json<StockAdjustmentResponse>) {
    let (status, result) = match adjustment {
        StockAdjustment::Adjusted => (StatusCode::CREATED, "adjusted"),
        StockAdjustment::NotProcessed => (StatusCode::SERVICE_UNAVAILABLE, "not_processed"),
    };
    (status, Json(StockAdjustmentResponse { result }))
}
