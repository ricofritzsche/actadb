use crate::{EventStore, StoreError};

#[test]
fn a_second_store_on_the_same_file_is_refused() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("events.redb");
    let _store = EventStore::open(&path)?;

    assert!(matches!(
        EventStore::open(&path),
        Err(StoreError::Storage(_))
    ));
    Ok(())
}
