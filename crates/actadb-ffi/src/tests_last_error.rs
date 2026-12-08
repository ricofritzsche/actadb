use std::ptr::{null, null_mut};

use tempfile::tempdir;

use crate::guard;
use crate::last_error::actadb_last_error_message;
use crate::status;
use crate::store_open::actadb_store_close;
use crate::store_query::actadb_store_query;
use crate::tests_support::{empty_selection, last_error, open_store, query, take_records};

fn fail_with_an_empty_query() {
    let mut selection = empty_selection();
    let status = unsafe { actadb_store_query(null(), null(), 0, &mut selection) };
    assert_eq!(status, status::INVALID_INPUT);
}

#[test]
fn the_length_of_the_whole_message_is_returned_without_a_buffer() {
    fail_with_an_empty_query();

    let length = unsafe { actadb_last_error_message(null_mut(), 0) };

    assert_eq!(length, "invalid input: a handle is null".len());
}

#[test]
fn a_small_buffer_gets_the_beginning_of_the_message() {
    fail_with_an_empty_query();
    let mut buffer = [0_u8; 7];

    let length = unsafe { actadb_last_error_message(buffer.as_mut_ptr(), buffer.len()) };

    assert_eq!(&buffer, b"invalid");
    assert_eq!(length, 31);
}

#[test]
fn a_call_that_succeeds_keeps_the_message_of_the_last_failure() {
    let directory = tempdir().unwrap();
    let store = open_store(&directory.path().join("events.redb"));
    fail_with_an_empty_query();

    take_records(query(store, &["A"]));

    assert_eq!(last_error(), "invalid input: a handle is null");
    unsafe { actadb_store_close(store) };
}

#[test]
fn a_panic_returns_the_status_panic_and_does_not_leave_the_library() {
    let status = guard::run(|| panic!("a test panic"));

    assert_eq!(status, status::PANIC);
    assert_eq!(last_error(), "the native library panicked");
}
