use std::ops::Bound::{Excluded, Unbounded};

use redb::ReadableTable;

use crate::record::encoding::decode_record;
use crate::{EventRecord, StoreError};

pub(crate) fn read_records_after(
    table: &impl ReadableTable<u64, &'static [u8]>,
    position: u64,
    limit: usize,
) -> Result<Vec<EventRecord>, StoreError> {
    table
        .range((Excluded(position), Unbounded))
        .map_err(StoreError::storage)?
        .take(limit)
        .map(|entry| {
            let (_, bytes) = entry.map_err(StoreError::storage)?;
            decode_record(bytes.value())
        })
        .collect()
}

pub(crate) fn last_position(
    table: &impl ReadableTable<u64, &'static [u8]>,
) -> Result<u64, StoreError> {
    Ok(table
        .last()
        .map_err(StoreError::storage)?
        .map_or(0, |(position, _)| position.value()))
}

pub(crate) fn read_records_at(
    table: &impl ReadableTable<u64, &'static [u8]>,
    positions: &[u64],
) -> Result<Vec<EventRecord>, StoreError> {
    positions
        .iter()
        .map(|position| {
            let bytes = table
                .get(*position)
                .map_err(StoreError::storage)?
                .ok_or_else(|| {
                    StoreError::Storage(format!("record at position {position} missing"))
                })?;
            decode_record(bytes.value())
        })
        .collect()
}
