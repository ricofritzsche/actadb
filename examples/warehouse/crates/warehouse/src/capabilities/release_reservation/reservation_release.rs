use super::ReservationReleaseRejection;

#[derive(Debug, PartialEq, Eq)]
pub enum ReservationRelease {
    Released,
    Rejected(ReservationReleaseRejection),
    NotProcessed,
}
