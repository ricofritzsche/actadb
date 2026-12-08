use actadb::{Checkpoint, ContextToken, Selection};

use crate::buffer;
use crate::failure::Failure;
use crate::records_frame::write_records;

/// The result of a query as the caller receives it. The caller frees `records` with
/// `actadb_buffer_free`, hands `token` to one append or frees it with `actadb_token_free`,
/// and frees `checkpoint` with `actadb_checkpoint_free`.
#[repr(C)]
pub struct RawSelection {
    pub records: *mut u8,
    pub records_length: usize,
    pub token: *mut ContextToken,
    pub checkpoint: *mut Checkpoint,
}

impl RawSelection {
    /// Moves the records, the token and the checkpoint of one read to the caller.
    pub(crate) fn from_selection(selection: Selection) -> Result<Self, Failure> {
        let (records, records_length) = buffer::into_raw(write_records(&selection.records)?);
        Ok(Self {
            records,
            records_length,
            token: Box::into_raw(Box::new(selection.token)),
            checkpoint: Box::into_raw(Box::new(selection.checkpoint)),
        })
    }
}
