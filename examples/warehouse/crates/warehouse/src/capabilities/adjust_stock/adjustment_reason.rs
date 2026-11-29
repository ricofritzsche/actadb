pub enum AdjustmentReason {
    Damage,
    Theft,
    CountError,
}

impl AdjustmentReason {
    /// Returns the stored reason text; performs no I/O.
    pub(super) fn stored_text(&self) -> &'static str {
        match self {
            Self::Damage => "damage",
            Self::Theft => "theft",
            Self::CountError => "count_error",
        }
    }
}
