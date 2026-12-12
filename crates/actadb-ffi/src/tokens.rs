use actadb::{Checkpoint, ContextToken};

/// Frees a token that was not handed to an append. A null pointer is ignored.
///
/// # Safety
///
/// `token` is null or a token from a query that was not used or freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn actadb_token_free(token: *mut ContextToken) {
    if token.is_null() {
        return;
    }
    // SAFETY: the caller guarantees a token that a query created with a box.
    drop(unsafe { Box::from_raw(token) });
}

/// Frees a checkpoint. A null pointer is ignored.
///
/// # Safety
///
/// `checkpoint` is null or a checkpoint from a query that was not freed before, and no other
/// call uses it at the same time or afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn actadb_checkpoint_free(checkpoint: *mut Checkpoint) {
    if checkpoint.is_null() {
        return;
    }
    // SAFETY: the caller guarantees a checkpoint that a query created with a box.
    drop(unsafe { Box::from_raw(checkpoint) });
}
