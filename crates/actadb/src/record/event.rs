/// An event handed to the store, with all fields set by the capability.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub event_type: String,
    pub payload: Vec<u8>,
}
