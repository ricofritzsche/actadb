use std::ptr::null_mut;

use actadb::EventReader;
use tempfile::tempdir;

use crate::buffer::actadb_buffer_free;
use crate::reader::{actadb_reader_close, actadb_reader_open, actadb_reader_records_after};
use crate::status;
use crate::store_open::actadb_store_close;
use crate::tests_support::{append, last_error, open_store, read_records};

fn records_after(
    reader: *const EventReader,
    position: u64,
    limit: u64,
) -> Vec<(u64, String, Vec<u8>)> {
    let mut records = null_mut();
    let mut length = 0;
    let status =
        unsafe { actadb_reader_records_after(reader, position, limit, &mut records, &mut length) };
    assert_eq!(status, 0);
    let read = read_records(records, length);
    unsafe { actadb_buffer_free(records, length) };
    read
}

#[test]
fn a_reader_beside_an_open_store_reads_all_types_in_the_order_of_their_positions() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("events.redb");
    let store = open_store(&path);
    append(store, &[("A", b"1"), ("B", b"2")], null_mut());
    let text = path.to_str().unwrap().as_bytes();
    let mut reader = null_mut();

    let status = unsafe { actadb_reader_open(text.as_ptr(), text.len(), &mut reader) };
    append(store, &[("C", b"3")], null_mut());

    assert_eq!(status, 0);
    let expected = [
        (1, "A".to_string(), b"1".to_vec()),
        (2, "B".to_string(), b"2".to_vec()),
        (3, "C".to_string(), b"3".to_vec()),
    ];
    assert_eq!(records_after(reader, 0, 10), expected);
    assert_eq!(
        records_after(reader, 1, 1),
        [(2, "B".to_string(), b"2".to_vec())]
    );
    assert_eq!(records_after(reader, 3, 10), []);
    unsafe {
        actadb_reader_close(reader);
        actadb_store_close(store);
    }
}

#[test]
fn a_reader_on_a_missing_file_returns_the_status_storage_and_creates_no_file() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("events.redb");
    let text = path.to_str().unwrap().as_bytes();
    let mut reader = null_mut();

    let status = unsafe { actadb_reader_open(text.as_ptr(), text.len(), &mut reader) };

    assert_eq!(status, status::STORAGE);
    assert!(last_error().starts_with("record storage failed: "));
    assert!(reader.is_null());
    assert!(!path.exists());
}

#[test]
fn a_null_reader_returns_the_status_invalid_input() {
    let mut records = null_mut();
    let mut length = 0;

    let status =
        unsafe { actadb_reader_records_after(std::ptr::null(), 0, 10, &mut records, &mut length) };

    assert_eq!(status, status::INVALID_INPUT);
    assert_eq!(last_error(), "invalid input: a handle is null");
}
