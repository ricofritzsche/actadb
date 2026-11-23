use super::read_selection::read_selection;
use crate::{Checkpoint, EventStore, Selection, StoreError};

impl EventStore {
    /// Reads the records of the checkpoint's query after the checkpoint in one transaction;
    /// does not change the checkpoint or data.
    pub fn query_after(&self, checkpoint: &Checkpoint) -> Result<Selection, StoreError> {
        read_selection(&self.database, checkpoint.query(), checkpoint.position())
    }
}
