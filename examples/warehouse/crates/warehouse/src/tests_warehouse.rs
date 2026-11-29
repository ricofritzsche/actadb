use providers::{FixedClock, SequenceSource};

use crate::Warehouse;

#[test]
fn open_with_a_file_path_in_an_existing_directory_returns_ok()
-> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    assert!(
        Warehouse::open(
            &directory.path().join("events.redb"),
            FixedClock(1000),
            SequenceSource::new()
        )
        .is_ok()
    );
    Ok(())
}

#[test]
fn open_with_a_file_path_in_a_missing_directory_returns_err()
-> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    assert!(
        Warehouse::open(
            &directory.path().join("missing").join("events.redb"),
            FixedClock(1000),
            SequenceSource::new()
        )
        .is_err()
    );
    Ok(())
}
