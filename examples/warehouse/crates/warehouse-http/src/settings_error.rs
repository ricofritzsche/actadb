use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum SettingsError {
    Missing(&'static str),
    NotAPort(String),
}

impl fmt::Display for SettingsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(name) => write!(formatter, "missing required setting {name}"),
            Self::NotAPort(value) => write!(formatter, "invalid port: {value}"),
        }
    }
}

impl std::error::Error for SettingsError {}
