use redb::ReadableDatabase;

use super::read_by_type::positions_after;
use super::read_records::{last_position, read_records_at};
use super::records_table::RECORDS;
use super::type_index_table::TYPE_INDEX;
use super::write_records::write_records;
use crate::{Event, EventRecord, EventStore, Query};

fn write(store: &EventStore, names: &[&str]) -> Result<(u64, u64), Box<dyn std::error::Error>> {
    let transaction = store.database.begin_write()?;
    let positions = {
        let mut table = transaction.open_table(RECORDS)?;
        let mut type_index = transaction.open_table(TYPE_INDEX)?;
        write_records(
            &mut table,
            &mut type_index,
            names
                .iter()
                .map(|name| Event {
                    event_type: (*name).into(),
                    payload: vec![0xFF],
                })
                .collect(),
            1000,
        )?
    };
    transaction.commit()?;
    Ok(positions)
}

#[test]
fn a_new_store_has_last_position_zero() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let store = EventStore::open(&directory.path().join("events.redb"))?;
    let transaction = store.database.begin_read()?;
    let table = transaction.open_table(RECORDS)?;
    assert_eq!(last_position(&table)?, 0);
    Ok(())
}

#[test]
fn one_write_stores_two_records_in_order_at_time_1000() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let store = EventStore::open(&directory.path().join("events.redb"))?;
    assert_eq!(write(&store, &["A", "B"])?, (1, 2));
    let transaction = store.database.begin_read()?;
    let table = transaction.open_table(RECORDS)?;
    let type_index = transaction.open_table(TYPE_INDEX)?;
    let positions = positions_after(&type_index, &Query::event_types(["A", "B"]), 0)?;
    assert_eq!(
        read_records_at(&table, &positions)?,
        vec![
            EventRecord {
                position: 1,
                recorded_at: 1000,
                event_type: "A".into(),
                payload: vec![0xFF],
            },
            EventRecord {
                position: 2,
                recorded_at: 1000,
                event_type: "B".into(),
                payload: vec![0xFF],
            },
        ]
    );
    Ok(())
}

#[test]
fn a_second_write_continues_at_position_three() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let store = EventStore::open(&directory.path().join("events.redb"))?;
    write(&store, &["A", "B"])?;
    assert_eq!(write(&store, &["C"])?, (3, 3));
    Ok(())
}

#[test]
fn reading_after_one_returns_records_two_and_three() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let store = EventStore::open(&directory.path().join("events.redb"))?;
    write(&store, &["A", "B"])?;
    write(&store, &["C"])?;
    let transaction = store.database.begin_read()?;
    let table = transaction.open_table(RECORDS)?;
    let type_index = transaction.open_table(TYPE_INDEX)?;
    let positions = positions_after(&type_index, &Query::event_types(["A", "B", "C"]), 1)?;
    assert_eq!(
        read_records_at(&table, &positions)?,
        vec![
            EventRecord {
                position: 2,
                recorded_at: 1000,
                event_type: "B".into(),
                payload: vec![0xFF],
            },
            EventRecord {
                position: 3,
                recorded_at: 1000,
                event_type: "C".into(),
                payload: vec![0xFF],
            },
        ]
    );
    Ok(())
}

#[test]
fn reopening_keeps_all_three_records() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("events.redb");
    {
        let store = EventStore::open(&path)?;
        write(&store, &["A", "B"])?;
        write(&store, &["C"])?;
    }
    let store = EventStore::open(&path)?;
    let transaction = store.database.begin_read()?;
    let table = transaction.open_table(RECORDS)?;
    let type_index = transaction.open_table(TYPE_INDEX)?;
    let positions = positions_after(&type_index, &Query::event_types(["A", "B", "C"]), 0)?;
    assert_eq!(last_position(&table)?, 3);
    assert_eq!(
        read_records_at(&table, &positions)?,
        vec![
            EventRecord {
                position: 1,
                recorded_at: 1000,
                event_type: "A".into(),
                payload: vec![0xFF],
            },
            EventRecord {
                position: 2,
                recorded_at: 1000,
                event_type: "B".into(),
                payload: vec![0xFF],
            },
            EventRecord {
                position: 3,
                recorded_at: 1000,
                event_type: "C".into(),
                payload: vec![0xFF],
            },
        ]
    );
    Ok(())
}
