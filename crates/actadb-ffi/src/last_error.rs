use std::cell::RefCell;

thread_local! {
    static MESSAGE: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Keeps the message of the last failure of the calling thread.
pub(crate) fn set(message: String) {
    MESSAGE.with(|kept| *kept.borrow_mut() = message);
}

/// Copies the message of the last failure of the calling thread into `buffer` as UTF-8 and
/// returns the length of the whole message in bytes. It copies at most `capacity` bytes and
/// adds no terminating zero. A call that returned status 0 does not change the message.
///
/// # Safety
///
/// `buffer` points to `capacity` writable bytes, or `capacity` is 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn actadb_last_error_message(buffer: *mut u8, capacity: usize) -> usize {
    MESSAGE.with(|kept| {
        let message = kept.borrow();
        let copied = message.len().min(capacity);
        if copied > 0 && !buffer.is_null() {
            // SAFETY: the caller guarantees `capacity` writable bytes, and `copied` is not larger.
            unsafe { std::ptr::copy_nonoverlapping(message.as_ptr(), buffer, copied) };
        }
        message.len()
    })
}
