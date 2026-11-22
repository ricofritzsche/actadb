use super::records_table::RECORDS;
use super::type_index_table::TYPE_INDEX;
use super::write_records::write_records;
use crate::{Event, EventStore, Query, StoreError};

fn seed(store: &EventStore) -> Result<(), Box<dyn std::error::Error>> {
    let transaction = store.database.begin_write()?;
    {
        let mut table = transaction.open_table(RECORDS)?;
        let mut type_index = transaction.open_table(TYPE_INDEX)?;
        write_records(
            &mut table,
            &mut type_index,
            ["A", "B", "A", "C"]
                .into_iter()
                .map(|name| Event {
                    event_type: name.into(),
                    payload: vec![],
                })
                .collect(),
            1000,
        )?;
    }
    transaction.commit()?;
    Ok(())
}

#[test]
fn query_a_returns_positions_one_and_three() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let store = EventStore::open(&directory.path().join("events.redb"))?;
    seed(&store)?;
    let selection = store.query(&Query::event_types(["A"]))?;
    assert_eq!(
        selection
            .records
            .iter()
            .map(|r| r.position)
            .collect::<Vec<_>>(),
        [1, 3]
    );
    Ok(())
}

#[test]
fn query_a_and_c_returns_positions_one_three_and_four() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let store = EventStore::open(&directory.path().join("events.redb"))?;
    seed(&store)?;
    let selection = store.query(&Query::event_types(["A", "C"]))?;
    assert_eq!(
        selection
            .records
            .iter()
            .map(|r| r.position)
            .collect::<Vec<_>>(),
        [1, 3, 4]
    );
    Ok(())
}

#[test]
fn query_x_returns_no_records() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let store = EventStore::open(&directory.path().join("events.redb"))?;
    seed(&store)?;
    assert!(store.query(&Query::event_types(["X"]))?.records.is_empty());
    Ok(())
}

#[test]
fn every_query_token_carries_the_whole_store_position_four()
-> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let store = EventStore::open(&directory.path().join("events.redb"))?;
    seed(&store)?;
    for names in [vec!["A"], vec!["A", "C"], vec!["X"]] {
        let query = Query::event_types(names);
        let selection = store.query(&query)?;
        assert_eq!(selection.token.position(), 4);
        assert_eq!(selection.token.query(), &query);
    }
    Ok(())
}

#[test]
fn a_new_store_returns_no_records_and_position_zero() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let store = EventStore::open(&directory.path().join("events.redb"))?;
    let selection = store.query(&Query::event_types(["A"]))?;
    assert!(selection.records.is_empty());
    assert_eq!(selection.token.position(), 0);
    Ok(())
}

#[test]
fn a_query_without_event_types_returns_empty_query() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let store = EventStore::open(&directory.path().join("events.redb"))?;
    assert!(matches!(
        store.query(&Query::event_types([] as [&str; 0])),
        Err(StoreError::EmptyQuery)
    ));
    Ok(())
}

#[test]
fn unsorted_duplicate_names_match_a_and_b_but_not_c() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let _store = EventStore::open(&directory.path().join("events.redb"))?;
    let query = Query::event_types(["B", "A", "B"]);
    assert!(query.event_type_names().iter().any(|name| name == "A"));
    assert!(query.event_type_names().iter().any(|name| name == "B"));
    assert!(!query.event_type_names().iter().any(|name| name == "C"));
    Ok(())
}
