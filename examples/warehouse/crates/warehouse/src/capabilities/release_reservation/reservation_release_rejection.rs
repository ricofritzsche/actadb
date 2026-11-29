#[derive(Debug, PartialEq, Eq)]
pub enum ReservationReleaseRejection {
    ReservationNotFound,
    AlreadyIssued,
    AlreadyReleased,
}
