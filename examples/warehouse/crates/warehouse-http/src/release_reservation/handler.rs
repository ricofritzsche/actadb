use std::sync::Arc;

use axum::{
    Json,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use warehouse::{
    Warehouse,
    capabilities::release_reservation::{
        ReleaseReservation, ReservationId, process_release_reservation,
    },
};

use super::{request::ReleaseReservationRequest, response::reservation_release_response};

/// Translates a release request and result to HTTP; does not apply reservation rules.
pub(crate) async fn release_reservation(
    State(warehouse): State<Arc<Warehouse>>,
    Json(request): Json<ReleaseReservationRequest>,
) -> Response {
    let command = ReleaseReservation {
        reservation_id: ReservationId(request.reservation_id),
    };
    match tokio::task::spawn_blocking(move || process_release_reservation(command, &warehouse))
        .await
    {
        Ok(Ok(release)) => reservation_release_response(release).into_response(),
        Ok(Err(error)) => {
            eprintln!("release_reservation_failed error={error}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
        Err(error) => {
            eprintln!("release_reservation_failed error={error}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}
