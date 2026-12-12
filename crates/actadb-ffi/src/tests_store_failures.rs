use std::ptr::{null, null_mut};

use tempfile::tempdir;

use crate::status;
use crate::store_append::actadb_store_append;
use crate::store_open::{actadb_store_close, actadb_store_open};
use crate::store_query::{actadb_store_query, actadb_store_query_after};
use crate::tests_support::{
    empty_commit, empty_selection, events_frame, last_error, names_frame, open_store,
};

#[test]
fn a_query_without_event_types_returns_the_status_empty_query() {
    let directory = tempdir().unwrap();
    let store = open_store(&directory.path().join("events.redb"));
    let mut selection = empty_selection();

    let status = unsafe { actadb_store_query(store, null(), 0, &mut selection) };

    assert_eq!(status, status::EMPTY_QUERY);
    assert_eq!(last_error(), "query has no event types");
    assert!(selection.records.is_null() && selection.token.is_null());
    unsafe { actadb_store_close(store) };
}

#[test]
fn an_append_without_events_returns_the_status_no_events() {
    let directory = tempdir().unwrap();
    let store = open_store(&directory.path().join("events.redb"));
    let mut commit = empty_commit();

    let status = unsafe { actadb_store_append(store, null(), 0, null_mut(), &mut commit) };

    assert_eq!(status, status::NO_EVENTS);
    assert_eq!(last_error(), "append has no events");
    assert_eq!(commit.kind, -1);
    unsafe { actadb_store_close(store) };
}

#[test]
fn a_file_in_a_missing_folder_returns_the_status_storage() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("missing").join("events.redb");
    let path = path.to_str().unwrap().as_bytes();
    let mut store = null_mut();

    let status = unsafe { actadb_store_open(path.as_ptr(), path.len(), &mut store) };

    assert_eq!(status, status::STORAGE);
    assert!(last_error().starts_with("record storage failed: "));
    assert!(store.is_null());
}

#[test]
fn a_null_store_returns_the_status_invalid_input() {
    let frame = names_frame(&["A"]);
    let mut selection = empty_selection();

    let status = unsafe { actadb_store_query(null(), frame.as_ptr(), frame.len(), &mut selection) };

    assert_eq!(status, status::INVALID_INPUT);
    assert_eq!(last_error(), "invalid input: a handle is null");
}

#[test]
fn a_null_checkpoint_returns_the_status_invalid_input() {
    let directory = tempdir().unwrap();
    let store = open_store(&directory.path().join("events.redb"));
    let mut selection = empty_selection();

    let status = unsafe { actadb_store_query_after(store, null(), &mut selection) };

    assert_eq!(status, status::INVALID_INPUT);
    assert_eq!(last_error(), "invalid input: a handle is null");
    unsafe { actadb_store_close(store) };
}

#[test]
fn a_null_result_pointer_returns_the_status_invalid_input_and_stores_nothing() {
    let directory = tempdir().unwrap();
    let store = open_store(&directory.path().join("events.redb"));
    let frame = events_frame(&[("A", b"1")]);

    let status =
        unsafe { actadb_store_append(store, frame.as_ptr(), frame.len(), null_mut(), null_mut()) };

    assert_eq!(status, status::INVALID_INPUT);
    assert_eq!(last_error(), "invalid input: a result pointer is null");
    let names = names_frame(&["A"]);
    let mut selection = empty_selection();
    let query_status =
        unsafe { actadb_store_query(store, names.as_ptr(), names.len(), &mut selection) };
    assert_eq!((query_status, selection.records_length), (0, 0));
    unsafe {
        crate::buffer::actadb_buffer_free(selection.records, selection.records_length);
        crate::tokens::actadb_token_free(selection.token);
        crate::tokens::actadb_checkpoint_free(selection.checkpoint);
        actadb_store_close(store);
    }
}

#[test]
fn a_frame_that_is_cut_off_returns_the_status_invalid_input() {
    let directory = tempdir().unwrap();
    let store = open_store(&directory.path().join("events.redb"));
    let frame = [1, 0, 0, 0, b'A'];
    let mut commit = empty_commit();

    let status =
        unsafe { actadb_store_append(store, frame.as_ptr(), frame.len(), null_mut(), &mut commit) };

    assert_eq!(status, status::INVALID_INPUT);
    assert_eq!(last_error(), "invalid input: a frame ends inside a length");
    unsafe { actadb_store_close(store) };
}
