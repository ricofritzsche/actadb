use std::ops::Bound::{Excluded, Included};

use redb::ReadableTable;

use crate::{Query, StoreError};

pub(crate) fn positions_after(
    type_index: &impl ReadableTable<(&'static str, u64), ()>,
    query: &Query,
    position: u64,
) -> Result<Vec<u64>, StoreError> {
    let mut positions = Vec::new();
    for name in query.event_type_names() {
        let entries = type_index
            .range((
                Excluded((name.as_str(), position)),
                Included((name.as_str(), u64::MAX)),
            ))
            .map_err(StoreError::storage)?;
        for entry in entries {
            let (key, _) = entry.map_err(StoreError::storage)?;
            positions.push(key.value().1);
        }
    }
    positions.sort_unstable();
    Ok(positions)
}

pub(crate) fn exists_after(
    type_index: &impl ReadableTable<(&'static str, u64), ()>,
    query: &Query,
    position: u64,
) -> Result<bool, StoreError> {
    for name in query.event_type_names() {
        let mut entries = type_index
            .range((
                Excluded((name.as_str(), position)),
                Included((name.as_str(), u64::MAX)),
            ))
            .map_err(StoreError::storage)?;
        if entries
            .next()
            .transpose()
            .map_err(StoreError::storage)?
            .is_some()
        {
            return Ok(true);
        }
    }
    Ok(false)
}
