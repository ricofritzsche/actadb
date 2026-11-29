use std::ffi::OsString;
use std::path::PathBuf;

/// What the command was asked to do: the storage file, and whether to wait for new records.
#[derive(Debug, PartialEq)]
pub(crate) struct Arguments {
    pub(crate) path: PathBuf,
    pub(crate) follow: bool,
}

impl Arguments {
    /// Reads the values after the program name: one path and optionally `--follow`, in any
    /// order. Returns `None` for anything else, also for another option; reads no file.
    pub(crate) fn parse(values: Vec<OsString>) -> Option<Self> {
        let mut path = None;
        let mut follow = false;
        for value in values {
            if value == "--follow" {
                follow = true;
            } else if path.is_some() || value.to_string_lossy().starts_with("--") {
                return None;
            } else {
                path = Some(PathBuf::from(value));
            }
        }
        Some(Self {
            path: path?,
            follow,
        })
    }
}
