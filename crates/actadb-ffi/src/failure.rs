use actadb::StoreError;

use crate::status;

/// Why a function of the C interface did not do its work.
#[derive(Debug)]
pub(crate) enum Failure {
    Store(StoreError),
    InvalidInput(&'static str),
}

impl Failure {
    /// The status for the caller, one number per kind of failure.
    pub(crate) fn status(&self) -> i32 {
        match self {
            Self::Store(StoreError::Encoding(_)) => status::ENCODING,
            Self::Store(StoreError::Storage(_)) => status::STORAGE,
            Self::Store(StoreError::EmptyQuery) => status::EMPTY_QUERY,
            Self::Store(StoreError::NoEvents) => status::NO_EVENTS,
            Self::InvalidInput(_) => status::INVALID_INPUT,
        }
    }

    /// The text that `actadb_last_error_message` hands to the caller.
    pub(crate) fn message(&self) -> String {
        match self {
            Self::Store(error) => error.to_string(),
            Self::InvalidInput(reason) => format!("invalid input: {reason}"),
        }
    }
}

impl From<StoreError> for Failure {
    fn from(error: StoreError) -> Self {
        Self::Store(error)
    }
}
