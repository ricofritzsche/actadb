use std::num::NonZeroU32;

use super::context::ReserveStockContext;
use super::reserve_stock::reserve_stock;
use super::{ReservationId, ReserveStock, StockReservation, StockReservationRejection};

fn command() -> ReserveStock {
    ReserveStock {
        sku: "A-1".to_owned(),
        quantity: NonZeroU32::new(5).unwrap(),
        order_ref: "SO-1".to_owned(),
    }
}

#[test]
fn five_available_reserves_five_and_produces_one_complete_event() {
    let (result, events) = reserve_stock(
        &command(),
        &ReserveStockContext { available: 5 },
        1000,
        &ReservationId("id-1".to_owned()),
    );
    assert_eq!(
        result,
        StockReservation::Reserved {
            reservation_id: ReservationId("id-1".to_owned())
        }
    );
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].reservation_id, "id-1");
    assert_eq!(events[0].sku, "A-1");
    assert_eq!(events[0].quantity, 5);
    assert_eq!(events[0].order_ref, "SO-1");
    assert_eq!(events[0].occurred_at, 1000);
}

#[test]
fn four_available_rejects_five_without_events() {
    let (result, events) = reserve_stock(
        &command(),
        &ReserveStockContext { available: 4 },
        1000,
        &ReservationId("id-1".to_owned()),
    );
    assert_eq!(
        result,
        StockReservation::Rejected(StockReservationRejection::InsufficientStock)
    );
    assert!(events.is_empty());
}

#[test]
fn zero_available_rejects_five_without_events() {
    let (result, events) = reserve_stock(
        &command(),
        &ReserveStockContext { available: 0 },
        1000,
        &ReservationId("id-1".to_owned()),
    );
    assert_eq!(
        result,
        StockReservation::Rejected(StockReservationRejection::InsufficientStock)
    );
    assert!(events.is_empty());
}
