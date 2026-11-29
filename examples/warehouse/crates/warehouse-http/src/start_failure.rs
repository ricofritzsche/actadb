use std::{fmt, io};

use warehouse::OpenError;

use crate::settings_error::SettingsError;

#[derive(Debug)]
pub enum StartFailure {
    Settings(SettingsError),
    Warehouse(OpenError),
    Io(io::Error),
}

impl fmt::Display for StartFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Settings(error) => error.fmt(formatter),
            Self::Warehouse(error) => error.fmt(formatter),
            Self::Io(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for StartFailure {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Settings(error) => Some(error),
            Self::Warehouse(error) => Some(error),
            Self::Io(error) => Some(error),
        }
    }
}
