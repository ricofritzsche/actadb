use crate::{Checkpoint, ContextToken, EventRecord};

/// Matching records in position order, with the token and the checkpoint of the same read.
#[derive(Debug)]
pub struct Selection {
    pub records: Vec<EventRecord>,
    pub token: ContextToken,
    pub checkpoint: Checkpoint,
}
