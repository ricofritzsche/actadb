use super::{ReservationId, StockReservationRejection};

#[derive(Debug, PartialEq, Eq)]
pub enum StockReservation {
    Reserved { reservation_id: ReservationId },
    Rejected(StockReservationRejection),
    NotProcessed,
}
