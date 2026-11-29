use crate::Warehouse;

use super::projection::{fold, query};
use super::{StockLevels, StockOverview, StockOverviewError};

/// Computes all on-hand quantities from stored receipts; does not persist the projection.
pub fn process_stock_overview(
    _query: StockOverview,
    warehouse: &Warehouse,
) -> Result<StockLevels, StockOverviewError> {
    let selection = warehouse
        .store
        .query(&query())
        .map_err(StockOverviewError::Store)?;
    fold(&selection.records)
}
