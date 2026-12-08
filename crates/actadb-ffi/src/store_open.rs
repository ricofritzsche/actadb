use std::path::Path;

use actadb::EventStore;

use crate::{guard, input};

/// Opens or creates the storage file at `path`, a UTF-8 text of `path_length` bytes, and
/// writes the handle of the store to `out_store`. The handle can be used from several
/// threads at the same time. It is closed with `actadb_store_close`.
///
/// # Safety
///
/// `path` points to `path_length` readable bytes, and `out_store` is null or points to a
/// writable place for one pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn actadb_store_open(
    path: *const u8,
    path_length: usize,
    out_store: *mut *mut EventStore,
) -> i32 {
    guard::run(|| {
        // SAFETY: the caller guarantees the place and the bytes as documented.
        let out_store = unsafe { input::target(out_store) }?;
        let path = unsafe { input::text(path, path_length) }?;
        let store = EventStore::open(Path::new(path))?;
        out_store.set(Box::into_raw(Box::new(store)));
        Ok(())
    })
}

/// Closes a store. A null pointer is ignored. It does not free tokens, checkpoints or
/// buffers that the store handed out.
///
/// # Safety
///
/// `store` is null or a handle from `actadb_store_open` that was not closed before, and no
/// other call uses it at the same time or afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn actadb_store_close(store: *mut EventStore) {
    if store.is_null() {
        return;
    }
    // SAFETY: the caller guarantees a handle that `actadb_store_open` created with a box.
    drop(unsafe { Box::from_raw(store) });
}
