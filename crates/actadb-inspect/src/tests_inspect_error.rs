use std::io;

use actadb::StoreError;

use crate::inspect_error::InspectError;

#[test]
fn a_store_error_keeps_its_message() {
    let error = InspectError::from(StoreError::EmptyQuery);
    assert_eq!(error.to_string(), "query has no event types");
}

#[test]
fn an_output_error_keeps_its_message() {
    let error = InspectError::from(io::Error::other("pipe closed"));
    assert_eq!(error.to_string(), "pipe closed");
}
