use axum::{Json, http::StatusCode};
use serde::Serialize;
use warehouse::capabilities::release_reservation::{
    ReservationRelease, ReservationReleaseRejection,
};

#[derive(Serialize)]
pub(crate) struct ReservationReleaseResponse {
    pub result: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<&'static str>,
}

/// Maps a reservation release to HTTP values; does not calculate or store a release.
pub(crate) fn reservation_release_response(
    release: ReservationRelease,
) -> (StatusCode, Json<ReservationReleaseResponse>) {
    let (status, result, reason) = match release {
        ReservationRelease::Released => (StatusCode::CREATED, "released", None),
        ReservationRelease::Rejected(ReservationReleaseRejection::ReservationNotFound) => (
            StatusCode::CONFLICT,
            "rejected",
            Some("reservation_not_found"),
        ),
        ReservationRelease::Rejected(ReservationReleaseRejection::AlreadyIssued) => {
            (StatusCode::CONFLICT, "rejected", Some("already_issued"))
        }
        ReservationRelease::Rejected(ReservationReleaseRejection::AlreadyReleased) => {
            (StatusCode::CONFLICT, "rejected", Some("already_released"))
        }
        ReservationRelease::NotProcessed => {
            (StatusCode::SERVICE_UNAVAILABLE, "not_processed", None)
        }
    };
    (status, Json(ReservationReleaseResponse { result, reason }))
}
