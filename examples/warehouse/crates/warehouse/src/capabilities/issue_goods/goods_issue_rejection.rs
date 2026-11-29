#[derive(Debug, PartialEq, Eq)]
pub enum GoodsIssueRejection {
    ReservationNotFound,
    AlreadyIssued,
    AlreadyReleased,
    InsufficientStock,
}
