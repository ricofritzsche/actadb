use std::path::Path;

use crate::{Event, EventReader, EventStore, StoreError};

fn fill(path: &Path) -> Result<(), StoreError> {
    let store = EventStore::open(path)?;
    store.append(
        vec![
            Event {
                event_type: "A".into(),
                payload: vec![1],
            },
            Event {
                event_type: "B".into(),
                payload: vec![2],
            },
            Event {
                event_type: "C".into(),
                payload: vec![3],
            },
        ],
        None,
    )?;
    Ok(())
}

#[test]
fn reads_all_types_in_position_order() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("events.redb");
    fill(&path)?;
    let reader = EventReader::open(&path)?;
    let records = reader.records_after(0, 10)?;
    assert_eq!(records.len(), 3);
    assert_eq!(
        (records[0].position, records[0].event_type.as_str()),
        (1, "A")
    );
    assert_eq!(
        (records[1].position, records[1].event_type.as_str()),
        (2, "B")
    );
    assert_eq!(
        (records[2].position, records[2].event_type.as_str()),
        (3, "C")
    );
    Ok(())
}

#[test]
fn reads_one_record_after_position_one() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("events.redb");
    fill(&path)?;
    let reader = EventReader::open(&path)?;
    let records = reader.records_after(1, 1)?;
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].position, 2);
    Ok(())
}

#[test]
fn reads_no_records_after_the_last_position() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("events.redb");
    fill(&path)?;
    let reader = EventReader::open(&path)?;
    assert!(reader.records_after(3, 10)?.is_empty());
    Ok(())
}

#[test]
fn opening_a_missing_file_fails_without_creating_it() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("missing.redb");
    assert!(matches!(
        EventReader::open(&path),
        Err(StoreError::Storage(_))
    ));
    assert!(!path.exists());
    Ok(())
}

#[test]
fn reading_leaves_the_storage_bytes_unchanged() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("events.redb");
    fill(&path)?;
    let before = std::fs::read(&path)?;
    {
        let reader = EventReader::open(&path)?;
        reader.records_after(0, 10)?;
    }
    assert_eq!(std::fs::read(&path)?, before);
    Ok(())
}

#[test]
fn zero_limit_returns_no_records() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("events.redb");
    fill(&path)?;
    let reader = EventReader::open(&path)?;
    assert!(reader.records_after(0, 0)?.is_empty());
    Ok(())
}

#[test]
fn maximum_position_returns_no_records() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("events.redb");
    fill(&path)?;
    let reader = EventReader::open(&path)?;
    assert!(reader.records_after(u64::MAX, 10)?.is_empty());
    Ok(())
}
