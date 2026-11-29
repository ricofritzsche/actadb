use std::sync::PoisonError;

use crate::Warehouse;

use super::projection::query;
use super::{StockLevels, StockOverview, StockOverviewError};

/// Computes all stock levels from stored events; does not persist the projection.
///
/// Kept projection: the capability keeps what it built from the events between requests
/// and reads only the events after its checkpoint.
pub fn process_stock_overview(
    _query: StockOverview,
    warehouse: &Warehouse,
) -> Result<StockLevels, StockOverviewError> {
    let mut kept = warehouse
        .stock_overview
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    let selection = match &kept.checkpoint {
        None => warehouse.store.query(&query()),
        Some(checkpoint) => warehouse.store.query_after(checkpoint),
    }
    .map_err(StockOverviewError::Store)?;
    kept.add(&selection.records)?;
    kept.checkpoint = Some(selection.checkpoint);
    Ok(kept.levels())
}
