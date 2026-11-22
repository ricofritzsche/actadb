/// The event types to read, without any payload filtering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query {
    event_types: Vec<String>,
}

impl Query {
    /// Collects event type names in sorted, unique order without reading the store.
    pub fn event_types(names: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let mut event_types: Vec<String> = names.into_iter().map(Into::into).collect();
        event_types.sort();
        event_types.dedup();
        Self { event_types }
    }

    pub(crate) fn event_type_names(&self) -> &[String] {
        &self.event_types
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.event_types.is_empty()
    }
}
