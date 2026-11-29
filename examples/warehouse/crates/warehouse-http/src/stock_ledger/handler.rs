use std::sync::Arc;

use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use warehouse::{
    Warehouse,
    capabilities::stock_ledger::{StockLedger, process_stock_ledger},
};

use super::{parameters::StockLedgerParameters, response::StockMovementsResponse};

/// Translates a ledger query and its answer to HTTP; does not compute or reorder movements.
pub(crate) async fn stock_ledger(
    State(warehouse): State<Arc<Warehouse>>,
    Query(parameters): Query<StockLedgerParameters>,
) -> Response {
    let query = StockLedger {
        sku: parameters.sku,
    };
    match tokio::task::spawn_blocking(move || process_stock_ledger(query, &warehouse)).await {
        Ok(Ok(movements)) => (
            StatusCode::OK,
            Json(StockMovementsResponse::from(movements)),
        )
            .into_response(),
        Ok(Err(error)) => {
            eprintln!("stock_ledger_failed error={error}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
        Err(error) => {
            eprintln!("stock_ledger_failed error={error}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}
