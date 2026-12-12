use actadb::Commit;

/// `kind` of an append that stored its events.
pub const COMMIT_APPENDED: i32 = 0;
/// `kind` of an append that the store refused. Nothing was stored.
pub const COMMIT_CONFLICT: i32 = 1;

/// The answer to an append as the caller receives it. The positions are 0 for a conflict.
#[repr(C)]
pub struct RawCommit {
    pub kind: i32,
    pub first_position: u64,
    pub last_position: u64,
}

impl From<Commit> for RawCommit {
    fn from(commit: Commit) -> Self {
        match commit {
            Commit::Appended {
                first_position,
                last_position,
            } => Self {
                kind: COMMIT_APPENDED,
                first_position,
                last_position,
            },
            Commit::Conflict => Self {
                kind: COMMIT_CONFLICT,
                first_position: 0,
                last_position: 0,
            },
        }
    }
}
