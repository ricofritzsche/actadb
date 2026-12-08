//! The caller uses a store, a reader and a checkpoint from several threads at the same time
//! and hands a token from one thread to another. This file does not compile if a type stops
//! allowing that.

use actadb::{Checkpoint, ContextToken, EventReader, EventStore};

const fn shared_between_threads<T: Send + Sync>() {}
const fn moved_between_threads<T: Send>() {}

const _: () = {
    shared_between_threads::<EventStore>();
    shared_between_threads::<EventReader>();
    shared_between_threads::<Checkpoint>();
    moved_between_threads::<ContextToken>();
};
