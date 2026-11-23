#![forbid(unsafe_code)]
#![doc = include_str!("../README.md")]

mod query;
mod reader;
mod record;
mod store;
mod store_error;

pub use query::{Checkpoint, ContextToken, Query, Selection};
pub use reader::EventReader;
pub use record::{Event, EventRecord};
pub use store::{Commit, EventStore};
pub use store_error::StoreError;
