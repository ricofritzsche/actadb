use super::IdentifierSource;

pub struct UuidSource;

impl IdentifierSource for UuidSource {
    fn new_identifier(&self) -> String {
        uuid::Uuid::new_v4().hyphenated().to_string()
    }
}
