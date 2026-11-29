use std::path::Path;

use redb::{ConcurrencyMode, Database, ReadOnlyDatabase, ReadableDatabase};

use crate::store::{RECORDS, read_records_after};
use crate::{EventRecord, StoreError};

/// A read-only view of every record in an existing storage file, for tools.
pub struct EventReader {
    database: ReadOnlyDatabase,
}

impl EventReader {
    /// Opens an existing storage file read-only without creating or changing it, also while a
    /// process has it open as a store.
    pub fn open(path: &Path) -> Result<EventReader, StoreError> {
        let database = Database::builder()
            .set_concurrency_mode(ConcurrencyMode::SingleWriter)
            .open_read_only(path)
            .map_err(StoreError::storage)?;
        Ok(Self { database })
    }

    /// Reads at most `limit` records after `position` in order, without filtering types.
    pub fn records_after(
        &self,
        position: u64,
        limit: usize,
    ) -> Result<Vec<EventRecord>, StoreError> {
        let transaction = self.database.begin_read().map_err(StoreError::storage)?;
        let table = transaction
            .open_table(RECORDS)
            .map_err(StoreError::storage)?;
        read_records_after(&table, position, limit)
    }
}
