#![deny(unsafe_op_in_unsafe_fn)]

mod buffer;
mod events_frame;
mod failure;
mod frame_reader;
mod guard;
mod input;
mod last_error;
mod names_frame;
mod raw_commit;
mod raw_selection;
mod reader;
mod records_frame;
mod status;
mod store_append;
mod store_open;
mod store_query;
mod thread_safety;
mod tokens;

#[cfg(test)]
mod tests_frames;
#[cfg(test)]
mod tests_last_error;
#[cfg(test)]
mod tests_reader;
#[cfg(test)]
mod tests_store;
#[cfg(test)]
mod tests_store_failures;
#[cfg(test)]
mod tests_support;
