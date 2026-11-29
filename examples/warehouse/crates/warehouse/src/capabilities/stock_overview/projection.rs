use actadb::Query;

use super::events::{
    GOODS_ISSUED, GOODS_RECEIVED, RESERVATION_RELEASED, STOCK_ADJUSTED, STOCK_RESERVED,
};

/// Builds the stock event query without reading the store.
pub(super) fn query() -> Query {
    Query::event_types([
        GOODS_RECEIVED,
        STOCK_RESERVED,
        GOODS_ISSUED,
        RESERVATION_RELEASED,
        STOCK_ADJUSTED,
    ])
}
