use actadb::Query;

use super::events::{GOODS_ISSUED, GOODS_RECEIVED, STOCK_ADJUSTED};

pub(super) struct AdjustStockContext {
    pub on_hand: i64,
}

/// Names exactly the events read by the kept context; does not access the store.
pub(super) fn query() -> Query {
    Query::event_types([GOODS_RECEIVED, GOODS_ISSUED, STOCK_ADJUSTED])
}
