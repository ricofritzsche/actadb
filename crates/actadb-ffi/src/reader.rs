use std::path::Path;

use actadb::EventReader;

use crate::records_frame::write_records;
use crate::{buffer, guard, input};

/// Opens an existing storage file read-only, also while a process has it open as a store,
/// and writes the handle of the reader to `out_reader`. It does not create a file. The
/// handle is closed with `actadb_reader_close`.
///
/// # Safety
///
/// `path` points to `path_length` readable bytes, and `out_reader` is null or points to a
/// writable place for one pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn actadb_reader_open(
    path: *const u8,
    path_length: usize,
    out_reader: *mut *mut EventReader,
) -> i32 {
    guard::run(|| {
        // SAFETY: the caller guarantees the place and the bytes as documented.
        let out_reader = unsafe { input::target(out_reader) }?;
        let path = unsafe { input::text(path, path_length) }?;
        let reader = EventReader::open(Path::new(path))?;
        out_reader.set(Box::into_raw(Box::new(reader)));
        Ok(())
    })
}

/// Reads at most `limit` records after `position`, without a filter by event type, and
/// writes them as a records frame to `out_records` and `out_records_length`. The caller
/// frees the frame with `actadb_buffer_free`.
///
/// # Safety
///
/// `reader` is null or an open reader, and both result pointers are null or point to a
/// writable place for one pointer and for one length.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn actadb_reader_records_after(
    reader: *const EventReader,
    position: u64,
    limit: u64,
    out_records: *mut *mut u8,
    out_records_length: *mut usize,
) -> i32 {
    guard::run(|| {
        // SAFETY: the caller guarantees both places and the handle as documented.
        let out_records = unsafe { input::target(out_records) }?;
        let out_records_length = unsafe { input::target(out_records_length) }?;
        let reader = unsafe { input::handle(reader) }?;
        let limit = usize::try_from(limit).unwrap_or(usize::MAX);
        let frame = write_records(&reader.records_after(position, limit)?)?;
        let (records, records_length) = buffer::into_raw(frame);
        out_records.set(records);
        out_records_length.set(records_length);
        Ok(())
    })
}

/// Closes a reader. A null pointer is ignored.
///
/// # Safety
///
/// `reader` is null or a handle from `actadb_reader_open` that was not closed before, and no
/// other call uses it at the same time or afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn actadb_reader_close(reader: *mut EventReader) {
    if reader.is_null() {
        return;
    }
    // SAFETY: the caller guarantees a handle that `actadb_reader_open` created with a box.
    drop(unsafe { Box::from_raw(reader) });
}
