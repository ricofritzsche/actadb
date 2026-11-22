use std::sync::Barrier;
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::{Commit, Event, EventStore, Query, StoreError};

fn events(names: &[&str]) -> Vec<Event> {
    names
        .iter()
        .map(|name| Event {
            event_type: (*name).into(),
            payload: vec![0xFF],
        })
        .collect()
}

#[test]
fn appending_a_and_b_assigns_positions_and_one_current_timestamp()
-> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let store = EventStore::open(&directory.path().join("events.redb"))?;
    let before = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis() as i64;
    let commit = store.append(events(&["A", "B"]), None)?;
    let after = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis() as i64;
    assert_eq!(
        commit,
        Commit::Appended {
            first_position: 1,
            last_position: 2
        }
    );
    let records = store.query(&Query::event_types(["A", "B"]))?.records;
    assert_eq!(records.len(), 2);
    assert_eq!((records[0].position, records[1].position), (1, 2));
    assert_eq!(
        (
            records[0].event_type.as_str(),
            records[1].event_type.as_str()
        ),
        ("A", "B")
    );
    assert_eq!(records[0].payload, [0xFF]);
    assert_eq!(records[1].payload, [0xFF]);
    assert_eq!(records[0].recorded_at, records[1].recorded_at);
    assert!((before..=after).contains(&records[0].recorded_at));
    Ok(())
}

#[test]
fn an_unrelated_record_after_the_query_allows_append() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let store = EventStore::open(&directory.path().join("events.redb"))?;
    let token = store.query(&Query::event_types(["A"]))?.token;
    store.append(events(&["B"]), None)?;
    assert_eq!(
        store.append(events(&["A"]), Some(token))?,
        Commit::Appended {
            first_position: 2,
            last_position: 2
        }
    );
    Ok(())
}

#[test]
fn a_matching_record_after_the_query_conflicts_without_writing()
-> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let store = EventStore::open(&directory.path().join("events.redb"))?;
    store.append(events(&["A"]), None)?;
    let token = store.query(&Query::event_types(["A"]))?.token;
    store.append(events(&["A"]), None)?;
    assert_eq!(store.append(events(&["A"]), Some(token))?, Commit::Conflict);
    assert_eq!(store.query(&Query::event_types(["A"]))?.records.len(), 2);
    Ok(())
}

#[test]
fn a_token_from_an_empty_store_conflicts_with_a_new_match() -> Result<(), Box<dyn std::error::Error>>
{
    let directory = tempfile::tempdir()?;
    let store = EventStore::open(&directory.path().join("events.redb"))?;
    let token = store.query(&Query::event_types(["A"]))?.token;
    store.append(events(&["A"]), None)?;
    assert_eq!(store.append(events(&["A"]), Some(token))?, Commit::Conflict);
    assert_eq!(store.query(&Query::event_types(["A"]))?.records.len(), 1);
    Ok(())
}

#[test]
fn a_conflict_rejects_the_whole_batch_including_b() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let store = EventStore::open(&directory.path().join("events.redb"))?;
    let token = store.query(&Query::event_types(["A"]))?.token;
    store.append(events(&["A"]), None)?;
    assert_eq!(
        store.append(events(&["A", "B"]), Some(token))?,
        Commit::Conflict
    );
    assert!(store.query(&Query::event_types(["B"]))?.records.is_empty());
    assert_eq!(
        store.query(&Query::event_types(["A", "B"]))?.records.len(),
        1
    );
    Ok(())
}

#[test]
fn empty_appends_with_and_without_a_token_store_nothing() -> Result<(), Box<dyn std::error::Error>>
{
    let directory = tempfile::tempdir()?;
    let store = EventStore::open(&directory.path().join("events.redb"))?;
    assert!(matches!(
        store.append(vec![], None),
        Err(StoreError::NoEvents)
    ));
    let token = store.query(&Query::event_types(["A"]))?.token;
    assert!(matches!(
        store.append(vec![], Some(token)),
        Err(StoreError::NoEvents)
    ));
    let selection = store.query(&Query::event_types(["A"]))?;
    assert!(selection.records.is_empty());
    assert_eq!(selection.token.position(), 0);
    Ok(())
}

#[test]
fn eight_concurrent_tokens_allow_one_append_and_seven_conflicts()
-> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let store = EventStore::open(&directory.path().join("events.redb"))?;
    let barrier = Barrier::new(8);
    thread::scope(|scope| -> Result<(), Box<dyn std::error::Error>> {
        let handles: Vec<_> = (0..8)
            .map(|_| {
                scope.spawn(|| {
                    let selection = store.query(&Query::event_types(["A"]));
                    barrier.wait();
                    store.append(events(&["A"]), Some(selection?.token))
                })
            })
            .collect();
        let (mut appended, mut conflicts) = (0, 0);
        for handle in handles {
            match handle.join().map_err(|_| "append thread panicked")?? {
                Commit::Appended {
                    first_position,
                    last_position,
                } => {
                    assert_eq!((first_position, last_position), (1, 1));
                    appended += 1;
                }
                Commit::Conflict => conflicts += 1,
            }
        }
        assert_eq!(appended, 1);
        assert_eq!(conflicts, 7);
        Ok(())
    })?;
    assert_eq!(store.query(&Query::event_types(["A"]))?.records.len(), 1);
    Ok(())
}
