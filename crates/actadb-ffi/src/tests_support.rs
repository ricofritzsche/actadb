//! What the tests of the C interface share: frames built by hand, calls with their checks,
//! and the reading of a records frame.

use std::path::Path;
use std::ptr::null_mut;

use actadb::{ContextToken, EventStore};

use crate::buffer::actadb_buffer_free;
use crate::last_error::actadb_last_error_message;
use crate::raw_commit::RawCommit;
use crate::raw_selection::RawSelection;
use crate::store_append::actadb_store_append;
use crate::store_open::actadb_store_open;
use crate::store_query::actadb_store_query;
use crate::tokens::{actadb_checkpoint_free, actadb_token_free};

/// One field: its length as 4 bytes, little-endian, and its bytes.
pub(crate) fn field(bytes: &[u8]) -> Vec<u8> {
    let mut field = (bytes.len() as u32).to_le_bytes().to_vec();
    field.extend_from_slice(bytes);
    field
}

pub(crate) fn names_frame(names: &[&str]) -> Vec<u8> {
    names
        .iter()
        .flat_map(|name| field(name.as_bytes()))
        .collect()
}

pub(crate) fn events_frame(events: &[(&str, &[u8])]) -> Vec<u8> {
    events
        .iter()
        .flat_map(|(event_type, payload)| [field(event_type.as_bytes()), field(payload)].concat())
        .collect()
}

pub(crate) fn open_store(path: &Path) -> *mut EventStore {
    let path = path.to_str().unwrap().as_bytes();
    let mut store = null_mut();
    let status = unsafe { actadb_store_open(path.as_ptr(), path.len(), &mut store) };
    assert_eq!(status, 0);
    store
}

pub(crate) fn empty_selection() -> RawSelection {
    RawSelection {
        records: null_mut(),
        records_length: 0,
        token: null_mut(),
        checkpoint: null_mut(),
    }
}

pub(crate) fn empty_commit() -> RawCommit {
    RawCommit {
        kind: -1,
        first_position: 0,
        last_position: 0,
    }
}

pub(crate) fn query(store: *const EventStore, names: &[&str]) -> RawSelection {
    let frame = names_frame(names);
    let mut selection = empty_selection();
    let status = unsafe { actadb_store_query(store, frame.as_ptr(), frame.len(), &mut selection) };
    assert_eq!(status, 0);
    selection
}

pub(crate) fn append(
    store: *const EventStore,
    events: &[(&str, &[u8])],
    token: *mut ContextToken,
) -> RawCommit {
    let frame = events_frame(events);
    let mut commit = empty_commit();
    let status =
        unsafe { actadb_store_append(store, frame.as_ptr(), frame.len(), token, &mut commit) };
    assert_eq!(status, 0);
    commit
}

/// The position, the type and the payload of every record of a records frame. The recorded
/// time is left out, because the clock of the store sets it.
pub(crate) fn read_records(records: *const u8, length: usize) -> Vec<(u64, String, Vec<u8>)> {
    let mut rest = unsafe { std::slice::from_raw_parts(records, length) };
    let mut read = Vec::new();
    while !rest.is_empty() {
        let position = u64::from_le_bytes(rest[..8].try_into().unwrap());
        let type_length = u32::from_le_bytes(rest[16..20].try_into().unwrap()) as usize;
        let event_type = String::from_utf8(rest[20..20 + type_length].to_vec()).unwrap();
        rest = &rest[20 + type_length..];
        let payload_length = u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
        read.push((position, event_type, rest[4..4 + payload_length].to_vec()));
        rest = &rest[4 + payload_length..];
    }
    read
}

/// Reads the records of a selection and frees everything the selection holds.
pub(crate) fn take_records(selection: RawSelection) -> Vec<(u64, String, Vec<u8>)> {
    let records = read_records(selection.records, selection.records_length);
    unsafe {
        actadb_buffer_free(selection.records, selection.records_length);
        actadb_token_free(selection.token);
        actadb_checkpoint_free(selection.checkpoint);
    }
    records
}

pub(crate) fn last_error() -> String {
    let mut buffer = vec![0_u8; 200];
    let length = unsafe { actadb_last_error_message(buffer.as_mut_ptr(), buffer.len()) };
    buffer.truncate(length);
    String::from_utf8(buffer).unwrap()
}
