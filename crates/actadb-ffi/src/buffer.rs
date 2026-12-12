/// Hands the bytes to the caller as a pointer and a length. The caller gives both back to
/// `actadb_buffer_free`.
pub(crate) fn into_raw(bytes: Vec<u8>) -> (*mut u8, usize) {
    let boxed = bytes.into_boxed_slice();
    let length = boxed.len();
    (Box::into_raw(boxed).cast::<u8>(), length)
}

/// Frees a buffer that a query or `actadb_reader_records_after` handed out. A null pointer is
/// ignored. It frees nothing else.
///
/// # Safety
///
/// `pointer` and `length` are null and 0, or exactly the pair that one call handed out, and
/// that pair was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn actadb_buffer_free(pointer: *mut u8, length: usize) {
    if pointer.is_null() {
        return;
    }
    // SAFETY: the caller guarantees the pair of `into_raw`, which came from a boxed slice.
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(pointer, length)) });
}
