use super::context::ReserveStockContext;
use super::events::StockReserved;
use super::{ReservationId, ReserveStock, StockReservation, StockReservationRejection};

/// Computes a reservation and its events from supplied values; performs no I/O.
pub(super) fn reserve_stock(
    command: &ReserveStock,
    context: &ReserveStockContext,
    occurred_at: i64,
    reservation_id: &ReservationId,
) -> (StockReservation, Vec<StockReserved>) {
    if u64::from(command.quantity.get()) > context.available {
        return (
            StockReservation::Rejected(StockReservationRejection::InsufficientStock),
            vec![],
        );
    }
    let event = StockReserved {
        reservation_id: reservation_id.0.clone(),
        sku: command.sku.clone(),
        quantity: command.quantity.get(),
        order_ref: command.order_ref.clone(),
        occurred_at,
    };
    (
        StockReservation::Reserved {
            reservation_id: reservation_id.clone(),
        },
        vec![event],
    )
}
