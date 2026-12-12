use actadb::{ContextToken, EventStore};

use crate::events_frame::read_events;
use crate::raw_commit::RawCommit;
use crate::{guard, input};

/// Stores the events in `events`, a frame with a type field and a payload field per event,
/// and writes the answer to `out_commit`. With a token the store refuses the append when an
/// event of the queried types was stored after the read of the token, and answers with a
/// conflict. `token` is null for an append without a condition. A token is consumed by this
/// call in every case, also on a failure, and must not be used or freed afterwards.
///
/// # Safety
///
/// `store` is null or an open store, `events` points to `events_length` readable bytes,
/// `token` is null or a token that was not used or freed, and `out_commit` is null or points
/// to a writable place for one `RawCommit`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn actadb_store_append(
    store: *const EventStore,
    events: *const u8,
    events_length: usize,
    token: *mut ContextToken,
    out_commit: *mut RawCommit,
) -> i32 {
    guard::run(|| {
        // SAFETY: the caller guarantees a token that `actadb_store_query` created with a box.
        let token = (!token.is_null()).then(|| *unsafe { Box::from_raw(token) });
        // SAFETY: the caller guarantees the place, the handle and the bytes as documented.
        let out_commit = unsafe { input::target(out_commit) }?;
        let store = unsafe { input::handle(store) }?;
        let events = read_events(unsafe { input::bytes(events, events_length) }?)?;
        out_commit.set(store.append(events, token)?.into());
        Ok(())
    })
}
