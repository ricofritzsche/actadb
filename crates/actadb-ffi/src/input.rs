use std::ptr::NonNull;

use crate::failure::Failure;

/// A place of the caller that receives one result value.
pub(crate) struct Target<T>(NonNull<T>);

impl<T> Target<T> {
    /// Writes the value without reading or dropping what the place held before.
    pub(crate) fn set(&self, value: T) {
        // SAFETY: `target` checked that the pointer is not null, and its caller guarantees a
        // writable, aligned place for one `T`.
        unsafe { self.0.as_ptr().write(value) };
    }
}

/// Checks that a result pointer is not null.
///
/// # Safety
///
/// `pointer` is null or points to a writable, aligned place for one `T`.
pub(crate) unsafe fn target<T>(pointer: *mut T) -> Result<Target<T>, Failure> {
    NonNull::new(pointer)
        .map(Target)
        .ok_or(Failure::InvalidInput("a result pointer is null"))
}

/// Borrows a handle that an open or a query function handed out.
///
/// # Safety
///
/// `pointer` is null or a handle of type `T` that was not closed or freed.
pub(crate) unsafe fn handle<'a, T>(pointer: *const T) -> Result<&'a T, Failure> {
    // SAFETY: the caller guarantees a live handle when the pointer is not null.
    unsafe { pointer.as_ref() }.ok_or(Failure::InvalidInput("a handle is null"))
}

/// Borrows the bytes of the caller. A length of 0 is an empty slice with any pointer.
///
/// # Safety
///
/// `pointer` points to `length` readable bytes, or `length` is 0.
pub(crate) unsafe fn bytes<'a>(pointer: *const u8, length: usize) -> Result<&'a [u8], Failure> {
    if length == 0 {
        return Ok(&[]);
    }
    if pointer.is_null() {
        return Err(Failure::InvalidInput("a byte pointer is null"));
    }
    // SAFETY: the pointer is not null, and the caller guarantees `length` readable bytes.
    Ok(unsafe { std::slice::from_raw_parts(pointer, length) })
}

/// Borrows the bytes of the caller as UTF-8 text.
///
/// # Safety
///
/// `pointer` points to `length` readable bytes, or `length` is 0.
pub(crate) unsafe fn text<'a>(pointer: *const u8, length: usize) -> Result<&'a str, Failure> {
    // SAFETY: the same guarantee as for `bytes`.
    let bytes = unsafe { bytes(pointer, length) }?;
    std::str::from_utf8(bytes).map_err(|_| Failure::InvalidInput("a text is not UTF-8"))
}
