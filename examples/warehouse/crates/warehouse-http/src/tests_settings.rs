use std::path::PathBuf;

use crate::{http_settings::read_http_settings, settings_error::SettingsError};

#[test]
fn reads_required_port_and_path() {
    let lookup = |name: &str| match name {
        "PORT" => Some("8080".to_owned()),
        "EVENT_STORE_PATH" => Some("/data/events.redb".to_owned()),
        _ => None,
    };
    let settings = read_http_settings(&lookup).unwrap();
    assert_eq!(settings.port, 8080);
    assert_eq!(
        settings.event_store_path,
        PathBuf::from("/data/events.redb")
    );
}

#[test]
fn missing_port_names_the_setting() {
    let lookup = |name: &str| match name {
        "EVENT_STORE_PATH" => Some("/data/events.redb".to_owned()),
        _ => None,
    };
    assert!(matches!(
        read_http_settings(&lookup),
        Err(SettingsError::Missing("PORT"))
    ));
}

#[test]
fn missing_path_names_the_setting() {
    let lookup = |name: &str| match name {
        "PORT" => Some("8080".to_owned()),
        _ => None,
    };
    assert!(matches!(
        read_http_settings(&lookup),
        Err(SettingsError::Missing("EVENT_STORE_PATH"))
    ));
}

#[test]
fn invalid_and_out_of_range_ports_keep_the_value() {
    let invalid = |name: &str| match name {
        "PORT" => Some("abc".to_owned()),
        "EVENT_STORE_PATH" => Some("/data/events.redb".to_owned()),
        _ => None,
    };
    assert!(
        matches!(read_http_settings(&invalid), Err(SettingsError::NotAPort(value)) if value == "abc")
    );
    let out_of_range = |name: &str| match name {
        "PORT" => Some("70000".to_owned()),
        "EVENT_STORE_PATH" => Some("/data/events.redb".to_owned()),
        _ => None,
    };
    assert!(
        matches!(read_http_settings(&out_of_range), Err(SettingsError::NotAPort(value)) if value == "70000")
    );
}
