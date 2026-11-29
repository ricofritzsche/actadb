use std::sync::Arc;

use axum::{
    Json,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use warehouse::{
    Warehouse,
    capabilities::stock_overview::{StockOverview, process_stock_overview},
};

use super::response::StockLevelsResponse;

/// Translates the stock overview result to HTTP; does not compute or reorder stock levels.
pub(crate) async fn stock_overview(State(warehouse): State<Arc<Warehouse>>) -> Response {
    match tokio::task::spawn_blocking(move || process_stock_overview(StockOverview, &warehouse))
        .await
    {
        Ok(Ok(levels)) => (StatusCode::OK, Json(StockLevelsResponse::from(levels))).into_response(),
        Ok(Err(error)) => {
            eprintln!("stock_overview_failed error={error}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
        Err(error) => {
            eprintln!("stock_overview_failed error={error}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}
