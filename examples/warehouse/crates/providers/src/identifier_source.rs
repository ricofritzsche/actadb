pub trait IdentifierSource: Send + Sync {
    /// Creates a new identifier; does not persist it.
    fn new_identifier(&self) -> String;
}
