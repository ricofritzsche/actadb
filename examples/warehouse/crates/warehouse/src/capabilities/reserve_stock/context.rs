use actadb::Query;

use super::events::{GOODS_RECEIVED, RESERVATION_RELEASED, STOCK_ADJUSTED, STOCK_RESERVED};

pub(super) struct ReserveStockContext {
    pub available: u64,
}

/// Names the events read by the kept context; does not query the store.
pub(super) fn query() -> Query {
    Query::event_types([
        GOODS_RECEIVED,
        STOCK_RESERVED,
        RESERVATION_RELEASED,
        STOCK_ADJUSTED,
    ])
}
