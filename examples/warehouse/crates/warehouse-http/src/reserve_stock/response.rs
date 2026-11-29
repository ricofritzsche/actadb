use axum::{Json, http::StatusCode};
use serde::Serialize;
use warehouse::capabilities::reserve_stock::{StockReservation, StockReservationRejection};

#[derive(Serialize)]
pub(crate) struct StockReservationResponse {
    pub result: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reservation_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<&'static str>,
}

/// Maps a reservation result to HTTP values; does not calculate or store a reservation.
pub(crate) fn stock_reservation_response(
    reservation: StockReservation,
) -> (StatusCode, Json<StockReservationResponse>) {
    let (status, body) = match reservation {
        StockReservation::Reserved { reservation_id } => (
            StatusCode::CREATED,
            StockReservationResponse {
                result: "reserved",
                reservation_id: Some(reservation_id.0),
                reason: None,
            },
        ),
        StockReservation::Rejected(StockReservationRejection::InsufficientStock) => (
            StatusCode::CONFLICT,
            StockReservationResponse {
                result: "rejected",
                reservation_id: None,
                reason: Some("insufficient_stock"),
            },
        ),
        StockReservation::NotProcessed => (
            StatusCode::SERVICE_UNAVAILABLE,
            StockReservationResponse {
                result: "not_processed",
                reservation_id: None,
                reason: None,
            },
        ),
    };
    (status, Json(body))
}
