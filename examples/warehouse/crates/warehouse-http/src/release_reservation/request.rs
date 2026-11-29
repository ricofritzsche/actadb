use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct ReleaseReservationRequest {
    pub reservation_id: String,
}
