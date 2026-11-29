use crate::Warehouse;

use super::projection::{fold, query};
use super::{StockLedger, StockLedgerError, StockMovements};

/// Computes an item's ledger from stored events; does not persist the projection.
pub fn process_stock_ledger(
    request: StockLedger,
    warehouse: &Warehouse,
) -> Result<StockMovements, StockLedgerError> {
    let selection = warehouse
        .store
        .query(&query())
        .map_err(StockLedgerError::Store)?;
    fold(&selection.records, &request.sku)
}
