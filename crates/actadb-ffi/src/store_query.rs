use actadb::{Checkpoint, EventStore, Query};

use crate::names_frame::read_names;
use crate::raw_selection::RawSelection;
use crate::{guard, input};

/// Reads the events of the event types in `names`, a frame with one text field per name, and
/// writes the records, a token and a checkpoint to `out_selection`. On a failure it writes
/// nothing.
///
/// # Safety
///
/// `store` is null or an open store, `names` points to `names_length` readable bytes, and
/// `out_selection` is null or points to a writable place for one `RawSelection`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn actadb_store_query(
    store: *const EventStore,
    names: *const u8,
    names_length: usize,
    out_selection: *mut RawSelection,
) -> i32 {
    guard::run(|| {
        // SAFETY: the caller guarantees the place, the handle and the bytes as documented.
        let out_selection = unsafe { input::target(out_selection) }?;
        let store = unsafe { input::handle(store) }?;
        let names = read_names(unsafe { input::bytes(names, names_length) }?)?;
        let selection = store.query(&Query::event_types(names))?;
        out_selection.set(RawSelection::from_selection(selection)?);
        Ok(())
    })
}

/// Reads the events that were stored after `checkpoint`, for the event types of the read
/// that returned it, and writes the result to `out_selection` like `actadb_store_query`.
/// The checkpoint is not consumed and can be used again.
///
/// # Safety
///
/// `store` is null or an open store, `checkpoint` is null or a checkpoint that was not
/// freed, and `out_selection` is null or points to a writable place for one `RawSelection`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn actadb_store_query_after(
    store: *const EventStore,
    checkpoint: *const Checkpoint,
    out_selection: *mut RawSelection,
) -> i32 {
    guard::run(|| {
        // SAFETY: the caller guarantees the place and both handles as documented.
        let out_selection = unsafe { input::target(out_selection) }?;
        let store = unsafe { input::handle(store) }?;
        let checkpoint = unsafe { input::handle(checkpoint) }?;
        let selection = store.query_after(checkpoint)?;
        out_selection.set(RawSelection::from_selection(selection)?);
        Ok(())
    })
}
