/// The positions appended, or a conflict that stored nothing.
#[derive(Debug, PartialEq, Eq)]
pub enum Commit {
    Appended {
        first_position: u64,
        last_position: u64,
    },
    Conflict,
}
