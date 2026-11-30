use std::path::Path;
use std::process::Command;

use crate::{Commit, Event, EventStore, Query};

/// Set for the second process of the test below: the path of the storage file.
const SECOND_PROCESS_PATH: &str = "ACTADB_TEST_SECOND_PROCESS_PATH";

fn event(name: &str) -> Event {
    Event {
        event_type: name.into(),
        payload: vec![1],
    }
}

#[test]
fn two_stores_on_the_same_file_continue_each_others_positions()
-> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("events.redb");
    let first = EventStore::open(&path)?;
    let second = EventStore::open(&path)?;

    let by_first = first.append(vec![event("A")], None)?;
    let by_second = second.append(vec![event("A")], None)?;

    assert_eq!(
        by_first,
        Commit::Appended {
            first_position: 1,
            last_position: 1
        }
    );
    assert_eq!(
        by_second,
        Commit::Appended {
            first_position: 2,
            last_position: 2
        }
    );
    Ok(())
}

/// Runs twice. The test process reads, starts itself a second time with only this test, and
/// then appends with the token of its read. The second process finds the path in its
/// environment, appends one event to the same file and ends.
#[test]
fn an_append_of_a_second_process_makes_the_token_conflict() -> Result<(), Box<dyn std::error::Error>>
{
    if let Ok(path) = std::env::var(SECOND_PROCESS_PATH) {
        let store = EventStore::open(Path::new(&path))?;
        store.append(vec![event("A")], None)?;
        return Ok(());
    }
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("events.redb");
    let store = EventStore::open(&path)?;
    store.append(vec![event("A")], None)?;
    let selection = store.query(&Query::event_types(["A"]))?;

    let second_process = Command::new(std::env::current_exe()?)
        .args([
            "--exact",
            "store::tests_open::an_append_of_a_second_process_makes_the_token_conflict",
        ])
        .env(SECOND_PROCESS_PATH, &path)
        .output()?;
    let commit = store.append(vec![event("A")], Some(selection.token))?;

    assert!(second_process.status.success());
    assert_eq!(commit, Commit::Conflict);
    let positions: Vec<u64> = store
        .query(&Query::event_types(["A"]))?
        .records
        .iter()
        .map(|record| record.position)
        .collect();
    assert_eq!(positions, vec![1, 2]);
    Ok(())
}
