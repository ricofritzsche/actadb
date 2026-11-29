use actadb::Query;

use super::events::{GOODS_ISSUED, RESERVATION_RELEASED, STOCK_RESERVED};

#[derive(Debug, PartialEq, Eq)]
pub(super) enum ReleaseReservationContext {
    NotFound,
    Open { sku: String, quantity: u32 },
    Issued,
    Released,
}

/// Names the events read by the kept context; does not query the store.
pub(super) fn query() -> Query {
    Query::event_types([STOCK_RESERVED, GOODS_ISSUED, RESERVATION_RELEASED])
}
