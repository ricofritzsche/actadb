use crate::{Commit, Event, EventRecord, EventStore, Query};

fn events(names: &[&str]) -> Vec<Event> {
    names
        .iter()
        .map(|name| Event {
            event_type: (*name).into(),
            payload: vec![0xFF],
        })
        .collect()
}

fn positions(records: &[EventRecord]) -> Vec<u64> {
    records.iter().map(|record| record.position).collect()
}

#[test]
fn query_after_returns_only_the_later_records_of_its_types()
-> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let store = EventStore::open(&directory.path().join("events.redb"))?;
    store.append(events(&["A", "B"]), None)?;
    let first = store.query(&Query::event_types(["A"]))?;
    assert_eq!(positions(&first.records), [1]);
    store.append(events(&["B", "A", "A"]), None)?;
    let later = store.query_after(&first.checkpoint)?;
    assert_eq!(positions(&later.records), [4, 5]);
    assert!(later.records.iter().all(|record| record.event_type == "A"));
    Ok(())
}

#[test]
fn query_after_returns_no_records_when_only_another_type_followed()
-> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let store = EventStore::open(&directory.path().join("events.redb"))?;
    store.append(events(&["A"]), None)?;
    let first = store.query(&Query::event_types(["A"]))?;
    store.append(events(&["B"]), None)?;
    assert!(store.query_after(&first.checkpoint)?.records.is_empty());
    Ok(())
}

#[test]
fn three_reads_in_a_row_return_every_record_exactly_once() -> Result<(), Box<dyn std::error::Error>>
{
    let directory = tempfile::tempdir()?;
    let store = EventStore::open(&directory.path().join("events.redb"))?;
    store.append(events(&["A"]), None)?;
    let first = store.query(&Query::event_types(["A"]))?;
    assert_eq!(positions(&first.records), [1]);
    store.append(events(&["A"]), None)?;
    let second = store.query_after(&first.checkpoint)?;
    assert_eq!(positions(&second.records), [2]);
    store.append(events(&["A", "B", "A"]), None)?;
    let third = store.query_after(&second.checkpoint)?;
    assert_eq!(positions(&third.records), [3, 5]);
    Ok(())
}

#[test]
fn a_checkpoint_of_an_empty_store_reads_what_is_stored_later()
-> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let store = EventStore::open(&directory.path().join("events.redb"))?;
    let first = store.query(&Query::event_types(["A"]))?;
    assert!(first.records.is_empty());
    store.append(events(&["A", "B"]), None)?;
    assert_eq!(
        positions(&store.query_after(&first.checkpoint)?.records),
        [1]
    );
    Ok(())
}

#[test]
fn query_after_with_two_types_orders_by_position() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let store = EventStore::open(&directory.path().join("events.redb"))?;
    let first = store.query(&Query::event_types(["A", "C"]))?;
    store.append(events(&["C", "B", "A"]), None)?;
    let later = store.query_after(&first.checkpoint)?;
    assert_eq!(positions(&later.records), [1, 3]);
    assert_eq!(
        (
            later.records[0].event_type.as_str(),
            later.records[1].event_type.as_str()
        ),
        ("C", "A")
    );
    Ok(())
}

#[test]
fn the_token_of_query_after_allows_an_append_after_an_unrelated_record()
-> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let store = EventStore::open(&directory.path().join("events.redb"))?;
    let first = store.query(&Query::event_types(["A"]))?;
    store.append(events(&["A"]), None)?;
    let later = store.query_after(&first.checkpoint)?;
    store.append(events(&["B"]), None)?;
    assert_eq!(
        store.append(events(&["A"]), Some(later.token))?,
        Commit::Appended {
            first_position: 3,
            last_position: 3
        }
    );
    Ok(())
}

#[test]
fn the_token_of_query_after_conflicts_after_a_matching_record()
-> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let store = EventStore::open(&directory.path().join("events.redb"))?;
    let first = store.query(&Query::event_types(["A"]))?;
    store.append(events(&["A"]), None)?;
    let later = store.query_after(&first.checkpoint)?;
    store.append(events(&["A"]), None)?;
    assert_eq!(
        store.append(events(&["A"]), Some(later.token))?,
        Commit::Conflict
    );
    assert_eq!(store.query(&Query::event_types(["A"]))?.records.len(), 2);
    Ok(())
}
