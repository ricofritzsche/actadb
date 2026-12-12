use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::failure::Failure;
use crate::{last_error, status};

/// Runs one function of the C interface and turns its result into a status. A failure and a
/// panic keep their message for `actadb_last_error_message`; no panic leaves the library.
pub(crate) fn run(operation: impl FnOnce() -> Result<(), Failure>) -> i32 {
    match catch_unwind(AssertUnwindSafe(operation)) {
        Ok(Ok(())) => status::OK,
        Ok(Err(failure)) => {
            last_error::set(failure.message());
            failure.status()
        }
        Err(_) => {
            last_error::set("the native library panicked".to_string());
            status::PANIC
        }
    }
}
