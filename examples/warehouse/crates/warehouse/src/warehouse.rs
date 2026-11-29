use std::path::Path;
use std::sync::Mutex;

use actadb::EventStore;
use providers::{Clock, IdentifierSource};

use crate::OpenError;
use crate::capabilities::{
    adjust_stock, issue_goods, release_reservation, reserve_stock, stock_overview,
};

const RETRY_ATTEMPTS: u32 = 3;

/// Owns the event store, the providers and what each capability keeps between requests.
pub struct Warehouse {
    pub(crate) store: EventStore,
    pub(crate) identifiers: Box<dyn IdentifierSource>,
    pub(crate) retry_attempts: u32,
    pub(crate) clock: Box<dyn Clock>,
    pub(crate) reserve_stock: Mutex<reserve_stock::KeptContext>,
    pub(crate) issue_goods: Mutex<issue_goods::KeptContext>,
    pub(crate) release_reservation: Mutex<release_reservation::KeptContext>,
    pub(crate) adjust_stock: Mutex<adjust_stock::KeptContext>,
    pub(crate) stock_overview: Mutex<stock_overview::KeptProjection>,
}

impl Warehouse {
    /// Opens the event store and keeps the providers; does not process a command or query.
    /// Every kept context starts empty and is filled by the first request of its capability.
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
            reserve_stock: Mutex::default(),
            issue_goods: Mutex::default(),
            release_reservation: Mutex::default(),
            adjust_stock: Mutex::default(),
            stock_overview: Mutex::default(),
        })
    }
}
