use std::sync::Arc;

use axum::{
    Json,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use warehouse::{
    Warehouse,
    capabilities::reserve_stock::{ReserveStock, process_reserve_stock},
};

use super::{request::ReserveStockRequest, response::stock_reservation_response};

/// Translates a stock reservation request and result to HTTP; does not apply stock rules.
pub(crate) async fn reserve_stock(
    State(warehouse): State<Arc<Warehouse>>,
    Json(request): Json<ReserveStockRequest>,
) -> Response {
    let command = ReserveStock {
        sku: request.sku,
        quantity: request.quantity,
        order_ref: request.order_ref,
    };
    match tokio::task::spawn_blocking(move || process_reserve_stock(command, &warehouse)).await {
        Ok(Ok(reservation)) => stock_reservation_response(reservation).into_response(),
        Ok(Err(error)) => {
            eprintln!("reserve_stock_failed error={error}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
        Err(error) => {
            eprintln!("reserve_stock_failed error={error}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}
