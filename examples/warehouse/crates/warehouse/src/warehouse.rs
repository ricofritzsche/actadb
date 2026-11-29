use std::path::Path;

use actadb::EventStore;
use providers::{Clock, IdentifierSource};

use crate::OpenError;

const RETRY_ATTEMPTS: u32 = 3;

/// Owns the event store and the providers used by the capabilities.
pub struct Warehouse {
    pub(crate) store: EventStore,
    pub(crate) identifiers: Box<dyn IdentifierSource>,
    pub(crate) retry_attempts: u32,
    pub(crate) clock: Box<dyn Clock>,
}

impl Warehouse {
    /// Opens the event store and keeps the providers; does not process a command or query.
    pub fn open(
        path: &Path,
        clock: impl Clock + 'static,
        identifiers: impl IdentifierSource + 'static,
    ) -> Result<Warehouse, OpenError> {
        let store = EventStore::open(path).map_err(OpenError::new)?;
        Ok(Self {
            store,
            identifiers: Box::new(identifiers),
            retry_attempts: RETRY_ATTEMPTS,
            clock: Box::new(clock),
        })
    }
}
