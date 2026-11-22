/// An event kept and returned by the store: the capability sets `event_type` and
/// `payload`; the store sets `position` and `recorded_at` (milliseconds since the
/// Unix epoch in UTC).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct EventRecord {
    pub position: u64,
    pub recorded_at: i64,
    pub event_type: String,
    pub payload: Vec<u8>,
}
