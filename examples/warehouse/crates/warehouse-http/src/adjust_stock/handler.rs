use super::{
    reason::AdjustStockReason, request::AdjustStockRequest, response::stock_adjustment_response,
};
use axum::{
    Json,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use std::sync::Arc;
use warehouse::{
    Warehouse,
    capabilities::adjust_stock::{AdjustStock, AdjustmentReason, process_adjust_stock},
};

/// Translates a count request and its result to HTTP; does not apply stock rules.
pub(crate) async fn adjust_stock(
    State(warehouse): State<Arc<Warehouse>>,
    Json(request): Json<AdjustStockRequest>,
) -> Response {
    let command = AdjustStock {
        sku: request.sku,
        counted_quantity: request.counted_quantity,
        reason: match request.reason {
            AdjustStockReason::Damage => AdjustmentReason::Damage,
            AdjustStockReason::Theft => AdjustmentReason::Theft,
            AdjustStockReason::CountError => AdjustmentReason::CountError,
        },
    };
    match tokio::task::spawn_blocking(move || process_adjust_stock(command, &warehouse)).await {
        Ok(Ok(adjustment)) => stock_adjustment_response(adjustment).into_response(),
        Ok(Err(error)) => {
            eprintln!("adjust_stock_failed error={error}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
        Err(error) => {
            eprintln!("adjust_stock_failed error={error}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}
