use std::sync::Arc;

use axum::{
    Json,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use warehouse::{
    Warehouse,
    capabilities::receive_goods::{GoodsReceipt, ReceiveGoods, process_receive_goods},
};

use super::{request::ReceiveGoodsRequest, response::GoodsReceiptResponse};

/// Translates a goods receipt and its result to HTTP; does not validate caller text.
pub(crate) async fn receive_goods(
    State(warehouse): State<Arc<Warehouse>>,
    Json(request): Json<ReceiveGoodsRequest>,
) -> Response {
    let command = ReceiveGoods {
        sku: request.sku,
        quantity: request.quantity,
        reference: request.reference,
    };
    match tokio::task::spawn_blocking(move || process_receive_goods(command, &warehouse)).await {
        Ok(Ok(GoodsReceipt::Received)) => (
            StatusCode::CREATED,
            Json(GoodsReceiptResponse { result: "received" }),
        )
            .into_response(),
        Ok(Err(error)) => {
            eprintln!("receive_goods_failed error={error}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
        Err(error) => {
            eprintln!("receive_goods_failed error={error}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}
