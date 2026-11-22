use std::fmt;
use std::io;

use actadb::StoreError;

/// A failure of the command: the storage file cannot be read, or a line cannot be written.
pub(crate) enum InspectError {
    Store(StoreError),
    Output(io::Error),
}

impl fmt::Display for InspectError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Store(error) => write!(formatter, "{error}"),
            Self::Output(error) => write!(formatter, "{error}"),
        }
    }
}

impl From<StoreError> for InspectError {
    fn from(error: StoreError) -> Self {
        Self::Store(error)
    }
}

impl From<io::Error> for InspectError {
    fn from(error: io::Error) -> Self {
        Self::Output(error)
    }
}
