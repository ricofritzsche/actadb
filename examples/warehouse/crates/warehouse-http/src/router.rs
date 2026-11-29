use std::sync::Arc;

use axum::{
    Router,
    routing::{get, post},
};

use crate::{
    adjust_stock::adjust_stock, issue_goods::issue_goods, receive_goods::receive_goods,
    release_reservation::release_reservation, reserve_stock::reserve_stock,
    stock_ledger::stock_ledger, stock_overview::stock_overview,
};
use warehouse::Warehouse;

/// Builds the HTTP router with the warehouse as state; does not open storage.
pub(crate) fn router(warehouse: Arc<Warehouse>) -> Router {
    Router::<Arc<Warehouse>>::new()
        .route("/goods-receipts", post(receive_goods))
        .route("/stock-reservations", post(reserve_stock))
        .route("/goods-issues", post(issue_goods))
        .route("/reservation-releases", post(release_reservation))
        .route("/stock-adjustments", post(adjust_stock))
        .route("/stock-levels", get(stock_overview))
        .route("/stock-ledger", get(stock_ledger))
        .with_state(warehouse)
}
