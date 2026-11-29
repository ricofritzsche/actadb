use crate::{Event, EventReader, EventStore};

fn event(name: &str) -> Event {
    Event {
        event_type: name.into(),
        payload: vec![1],
    }
}

#[test]
fn reads_beside_an_open_store() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("events.redb");
    let store = EventStore::open(&path)?;
    store.append(vec![event("A")], None)?;

    let reader = EventReader::open(&path)?;
    let records = reader.records_after(0, 10)?;

    assert_eq!(records.len(), 1);
    assert_eq!(
        (records[0].position, records[0].event_type.as_str()),
        (1, "A")
    );
    Ok(())
}

#[test]
fn returns_what_the_store_appends_after_the_reader_was_opened()
-> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("events.redb");
    let store = EventStore::open(&path)?;
    store.append(vec![event("A")], None)?;
    let reader = EventReader::open(&path)?;

    store.append(vec![event("B")], None)?;
    let records = reader.records_after(1, 10)?;

    assert_eq!(records.len(), 1);
    assert_eq!(
        (records[0].position, records[0].event_type.as_str()),
        (2, "B")
    );
    Ok(())
}
