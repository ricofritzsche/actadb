use redb::{ReadableDatabase, ReadableTable};

use super::read_by_type::{exists_after, positions_after};
use super::records_table::RECORDS;
use super::type_index_table::TYPE_INDEX;
use super::write_records::write_records;
use crate::{Event, EventStore, Query, StoreError};

fn seed(store: &EventStore, names: &[&str]) -> Result<(), Box<dyn std::error::Error>> {
    let transaction = store.database.begin_write()?;
    {
        let mut records = transaction.open_table(RECORDS)?;
        let mut type_index = transaction.open_table(TYPE_INDEX)?;
        write_records(
            &mut records,
            &mut type_index,
            names
                .iter()
                .map(|name| Event {
                    event_type: (*name).into(),
                    payload: vec![],
                })
                .collect(),
            1000,
        )?;
    }
    transaction.commit()?;
    Ok(())
}

fn check_seed_positions(
    type_index: &impl ReadableTable<(&'static str, u64), ()>,
) -> Result<(), StoreError> {
    assert_eq!(
        positions_after(type_index, &Query::event_types(["A"]), 0)?,
        [1, 3]
    );
    assert_eq!(
        positions_after(type_index, &Query::event_types(["A", "C"]), 0)?,
        [1, 3, 4]
    );
    assert_eq!(
        positions_after(type_index, &Query::event_types(["A"]), 1)?,
        [3]
    );
    assert!(positions_after(type_index, &Query::event_types(["X"]), 0)?.is_empty());
    Ok(())
}

#[test]
fn positions_are_filtered_by_type_and_ordered_after_the_given_position()
-> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let store = EventStore::open(&directory.path().join("events.redb"))?;
    seed(&store, &["A", "B", "A", "C"])?;
    let transaction = store.database.begin_read()?;
    let type_index = transaction.open_table(TYPE_INDEX)?;
    check_seed_positions(&type_index)?;
    Ok(())
}

#[test]
fn existence_checks_only_records_of_the_given_types_after_the_position()
-> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let store = EventStore::open(&directory.path().join("events.redb"))?;
    seed(&store, &["A", "B", "A", "C"])?;
    let transaction = store.database.begin_read()?;
    let type_index = transaction.open_table(TYPE_INDEX)?;
    assert!(exists_after(&type_index, &Query::event_types(["A"]), 2)?);
    assert!(!exists_after(&type_index, &Query::event_types(["A"]), 3)?);
    assert!(exists_after(&type_index, &Query::event_types(["C"]), 3)?);
    assert!(!exists_after(&type_index, &Query::event_types(["B"]), 2)?);
    Ok(())
}

#[test]
fn type_a_does_not_match_the_prefix_of_type_ab() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let store = EventStore::open(&directory.path().join("events.redb"))?;
    seed(&store, &["A", "AB"])?;
    let transaction = store.database.begin_read()?;
    let type_index = transaction.open_table(TYPE_INDEX)?;
    assert_eq!(
        positions_after(&type_index, &Query::event_types(["A"]), 0)?,
        [1]
    );
    assert!(!exists_after(&type_index, &Query::event_types(["A"]), 1)?);
    Ok(())
}

#[test]
fn reopening_preserves_the_indexed_positions() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("events.redb");
    {
        let store = EventStore::open(&path)?;
        seed(&store, &["A", "B", "A", "C"])?;
    }
    let store = EventStore::open(&path)?;
    let transaction = store.database.begin_read()?;
    let type_index = transaction.open_table(TYPE_INDEX)?;
    check_seed_positions(&type_index)?;
    Ok(())
}
