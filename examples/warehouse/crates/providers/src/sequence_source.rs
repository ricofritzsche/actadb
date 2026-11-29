use std::sync::atomic::{AtomicU64, Ordering};

use super::IdentifierSource;

/// Creates sequential identifiers and is meant for tests.
#[derive(Default)]
pub struct SequenceSource {
    count: AtomicU64,
}

impl SequenceSource {
    /// Starts a fresh sequence; does not share a counter with other sources.
    pub fn new() -> SequenceSource {
        Self::default()
    }
}

impl IdentifierSource for SequenceSource {
    fn new_identifier(&self) -> String {
        let number = self.count.fetch_add(1, Ordering::SeqCst) + 1;
        format!("id-{number}")
    }
}
