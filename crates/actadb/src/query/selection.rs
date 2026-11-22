use crate::{ContextToken, EventRecord};

/// Matching records in position order and the context of the same read.
#[derive(Debug)]
pub struct Selection {
    pub records: Vec<EventRecord>,
    pub token: ContextToken,
}
