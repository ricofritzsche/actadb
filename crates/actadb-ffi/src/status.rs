//! The status that every function of the C interface returns.

pub(crate) const OK: i32 = 0;
pub(crate) const ENCODING: i32 = 1;
pub(crate) const STORAGE: i32 = 2;
pub(crate) const EMPTY_QUERY: i32 = 3;
pub(crate) const NO_EVENTS: i32 = 4;
pub(crate) const INVALID_INPUT: i32 = 5;
pub(crate) const PANIC: i32 = 6;
