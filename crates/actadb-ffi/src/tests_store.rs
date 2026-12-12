use std::ptr::null_mut;

use tempfile::tempdir;

use crate::buffer::actadb_buffer_free;
use crate::raw_commit::{COMMIT_APPENDED, COMMIT_CONFLICT};
use crate::store_open::actadb_store_close;
use crate::store_query::actadb_store_query_after;
use crate::tests_support::{append, empty_selection, open_store, query, take_records};
use crate::tokens::{actadb_checkpoint_free, actadb_token_free};

#[test]
fn an_append_without_a_token_stores_its_events_at_the_next_positions() {
    let directory = tempdir().unwrap();
    let store = open_store(&directory.path().join("events.redb"));

    let first = append(store, &[("A", b"1"), ("B", b"2")], null_mut());
    let second = append(store, &[("A", b"3")], null_mut());

    assert_eq!(
        (first.kind, first.first_position, first.last_position),
        (COMMIT_APPENDED, 1, 2)
    );
    assert_eq!(
        (second.kind, second.first_position, second.last_position),
        (COMMIT_APPENDED, 3, 3)
    );
    unsafe { actadb_store_close(store) };
}

#[test]
fn a_query_returns_the_records_of_its_types_in_the_order_of_their_positions() {
    let directory = tempdir().unwrap();
    let store = open_store(&directory.path().join("events.redb"));
    append(store, &[("A", b"1"), ("B", b"2"), ("C", b"3")], null_mut());

    let records = take_records(query(store, &["C", "A"]));

    let expected = [
        (1, "A".to_string(), b"1".to_vec()),
        (3, "C".to_string(), b"3".to_vec()),
    ];
    assert_eq!(records, expected);
    unsafe { actadb_store_close(store) };
}

#[test]
fn a_token_conflicts_after_a_new_record_of_a_queried_type_and_stores_nothing() {
    let directory = tempdir().unwrap();
    let store = open_store(&directory.path().join("events.redb"));
    let selection = query(store, &["A"]);
    append(store, &[("A", b"1")], null_mut());

    let commit = append(store, &[("A", b"2")], selection.token);

    assert_eq!(
        (commit.kind, commit.first_position, commit.last_position),
        (COMMIT_CONFLICT, 0, 0)
    );
    assert_eq!(
        take_records(query(store, &["A"])),
        [(1, "A".to_string(), b"1".to_vec())]
    );
    unsafe {
        actadb_buffer_free(selection.records, selection.records_length);
        actadb_checkpoint_free(selection.checkpoint);
        actadb_store_close(store);
    }
}

#[test]
fn a_token_allows_the_append_after_a_record_of_another_type() {
    let directory = tempdir().unwrap();
    let store = open_store(&directory.path().join("events.redb"));
    let selection = query(store, &["A"]);
    append(store, &[("B", b"1")], null_mut());

    let commit = append(store, &[("A", b"2")], selection.token);

    assert_eq!(
        (commit.kind, commit.first_position, commit.last_position),
        (COMMIT_APPENDED, 2, 2)
    );
    unsafe {
        actadb_buffer_free(selection.records, selection.records_length);
        actadb_checkpoint_free(selection.checkpoint);
        actadb_store_close(store);
    }
}

#[test]
fn a_query_after_a_checkpoint_returns_only_the_later_records_of_its_types() {
    let directory = tempdir().unwrap();
    let store = open_store(&directory.path().join("events.redb"));
    append(store, &[("A", b"1")], null_mut());
    let first = query(store, &["A"]);
    append(store, &[("B", b"2"), ("A", b"3")], null_mut());

    let mut later = empty_selection();
    let status = unsafe { actadb_store_query_after(store, first.checkpoint, &mut later) };

    assert_eq!(status, 0);
    assert_eq!(take_records(later), [(3, "A".to_string(), b"3".to_vec())]);
    assert_eq!(take_records(first), [(1, "A".to_string(), b"1".to_vec())]);
    unsafe { actadb_store_close(store) };
}

#[test]
fn a_checkpoint_can_be_used_for_more_than_one_read() {
    let directory = tempdir().unwrap();
    let store = open_store(&directory.path().join("events.redb"));
    let first = query(store, &["A"]);
    append(store, &[("A", b"1")], null_mut());

    let mut second = empty_selection();
    let mut third = empty_selection();
    let second_status = unsafe { actadb_store_query_after(store, first.checkpoint, &mut second) };
    let third_status = unsafe { actadb_store_query_after(store, first.checkpoint, &mut third) };

    assert_eq!((second_status, third_status), (0, 0));
    assert_eq!(take_records(second), [(1, "A".to_string(), b"1".to_vec())]);
    assert_eq!(take_records(third), [(1, "A".to_string(), b"1".to_vec())]);
    assert_eq!(take_records(first), []);
    unsafe { actadb_store_close(store) };
}

#[test]
fn the_token_of_a_query_after_a_checkpoint_conflicts_like_the_token_of_a_query() {
    let directory = tempdir().unwrap();
    let store = open_store(&directory.path().join("events.redb"));
    let first = query(store, &["A"]);
    let mut later = empty_selection();
    let status = unsafe { actadb_store_query_after(store, first.checkpoint, &mut later) };
    append(store, &[("A", b"1")], null_mut());

    let commit = append(store, &[("A", b"2")], later.token);

    assert_eq!(status, 0);
    assert_eq!(commit.kind, COMMIT_CONFLICT);
    unsafe {
        actadb_buffer_free(later.records, later.records_length);
        actadb_checkpoint_free(later.checkpoint);
        actadb_token_free(first.token);
        actadb_buffer_free(first.records, first.records_length);
        actadb_checkpoint_free(first.checkpoint);
        actadb_store_close(store);
    }
}
