use std::path::PathBuf;

use crate::settings_error::SettingsError;

pub struct HttpSettings {
    pub port: u16,
    pub event_store_path: PathBuf,
}

/// Reads the two required HTTP settings; does not supply defaults or open the store.
pub fn read_http_settings(
    lookup: &dyn Fn(&str) -> Option<String>,
) -> Result<HttpSettings, SettingsError> {
    let value = lookup("PORT").ok_or(SettingsError::Missing("PORT"))?;
    let port = value.parse().map_err(|_| SettingsError::NotAPort(value))?;
    let event_store_path = lookup("EVENT_STORE_PATH")
        .ok_or(SettingsError::Missing("EVENT_STORE_PATH"))?
        .into();
    Ok(HttpSettings {
        port,
        event_store_path,
    })
}
