# ActaDB

## The name

*Acta* is Latin for "things that have been done". In ancient Rome the *Acta Diurna* were the daily public notices of what had happened in the city, posted in places such as the Forum. ActaDB keeps this kind of record for an application: what happened, in the order it was stored.

## Purpose

The store keeps records with a position, a recorded time, an event type and opaque payload bytes (`crates/actadb/src/record/event_record.rs`).
An application reads with `query` and `query_after` and writes with `append` (`crates/actadb/src/store/query_events.rs`, `crates/actadb/src/store/query_after.rs`, `crates/actadb/src/store/append_events.rs`).
It has no domain-specific event definitions or rules: the input is a type name and bytes (`crates/actadb/src/record/event.rs`, `crates/actadb/src/lib.rs`).

## Example

The function `claim_name` stores a name only if no one has claimed it before.

```rust,no_run
use std::path::Path;

use actadb::{Commit, Event, EventStore, Query, StoreError};

#[derive(Debug, PartialEq)]
enum Claim {
    Claimed,
    Taken,
    NotProcessed,
}

fn claim_name(store: &EventStore, name: &str) -> Result<Claim, StoreError> {
    let query = Query::event_types(["NameClaimed"]);
    for _attempt in 1..=3 {
        let selection = store.query(&query)?;
        let taken = selection
            .records
            .iter()
            .any(|record| record.payload == name.as_bytes());
        if taken {
            return Ok(Claim::Taken);
        }
        let event = Event {
            event_type: "NameClaimed".to_string(),
            payload: name.as_bytes().to_vec(),
        };
        match store.append(vec![event], Some(selection.token))? {
            Commit::Appended { .. } => return Ok(Claim::Claimed),
            Commit::Conflict => continue,
        }
    }
    Ok(Claim::NotProcessed)
}

fn main() -> Result<(), StoreError> {
    let store = EventStore::open(Path::new("events.redb"))?;
    println!("first call: {:?}", claim_name(&store, "ada")?);
    println!("second call: {:?}", claim_name(&store, "ada")?);
    Ok(())
}
```

The first run prints `Claimed` and `Taken`. Every later run prints `Taken` twice, because `events.redb` still holds the name.

The query returns all `NameClaimed` records and a context token. The append with this token stores the event only if no `NameClaimed` record was stored after the query. Every `NameClaimed` record that another caller stores in between causes `Commit::Conflict`, also one for another name. After a conflict the function queries again, because its check must run on the new records. After 3 attempts it returns `NotProcessed`, and the caller can send the request again.

## Example with a checkpoint

This version of `claim_name` keeps the names it has read, so that a call reads only the records that are new.

```rust,no_run
use std::collections::BTreeSet;
use std::path::Path;

use actadb::{Checkpoint, Commit, Event, EventStore, Query, StoreError};

#[derive(Debug, PartialEq)]
enum Claim {
    Claimed,
    Taken,
    NotProcessed,
}

struct ClaimedNames {
    names: BTreeSet<Vec<u8>>,
    checkpoint: Option<Checkpoint>,
}

fn claim_name(
    store: &EventStore,
    claimed: &mut ClaimedNames,
    name: &str,
) -> Result<Claim, StoreError> {
    for _attempt in 1..=3 {
        let selection = match &claimed.checkpoint {
            None => store.query(&Query::event_types(["NameClaimed"]))?,
            Some(checkpoint) => store.query_after(checkpoint)?,
        };
        for record in selection.records {
            claimed.names.insert(record.payload);
        }
        claimed.checkpoint = Some(selection.checkpoint);
        if claimed.names.contains(name.as_bytes()) {
            return Ok(Claim::Taken);
        }
        let event = Event {
            event_type: "NameClaimed".to_string(),
            payload: name.as_bytes().to_vec(),
        };
        match store.append(vec![event], Some(selection.token))? {
            Commit::Appended { .. } => return Ok(Claim::Claimed),
            Commit::Conflict => continue,
        }
    }
    Ok(Claim::NotProcessed)
}

fn main() -> Result<(), StoreError> {
    let store = EventStore::open(Path::new("events.redb"))?;
    let mut claimed = ClaimedNames {
        names: BTreeSet::new(),
        checkpoint: None,
    };
    println!("first call: {:?}", claim_name(&store, &mut claimed, "ada")?);
    println!("second call: {:?}", claim_name(&store, &mut claimed, "ada")?);
    Ok(())
}
```

The first call reads all `NameClaimed` records with `query`. Every later call reads with `query_after` only the records that were stored after the checkpoint, and adds their names to the kept names. These records include the ones the function appended itself. The token of each read is used for the append as in the first example, and after a conflict the next attempt reads the records that caused it.

The kept names and the checkpoint always change together. `&mut ClaimedNames` makes sure that only one call at a time changes them. A program that shares them between threads puts both behind one lock. The store does not keep them: after a restart the first call reads all records again.

## Public interface

The public types are re-exported by `crates/actadb/src/lib.rs`:

| Type | Meaning and defining file |
|---|---|
| `EventStore` | The storage file used by an application; `crates/actadb/src/store/event_store.rs`. |
| `EventReader` | A separate read-only view used by tools; `crates/actadb/src/reader/event_reader.rs`. |
| `Event` | Input event type and payload bytes; `crates/actadb/src/record/event.rs`. |
| `EventRecord` | Stored position, recorded time, event type and payload bytes; `crates/actadb/src/record/event_record.rs`. |
| `Query` | Sorted, unique event type names; `crates/actadb/src/query/query.rs`. |
| `Selection` | Matching records, the token and the checkpoint from the same read; `crates/actadb/src/query/selection.rs`, `crates/actadb/src/store/read_selection.rs`. |
| `ContextToken` | Opaque query and last store position, consumed by append; `crates/actadb/src/query/context_token.rs`, `crates/actadb/src/store/append_events.rs`. |
| `Checkpoint` | Opaque query and last store position, kept by the caller and handed to `query_after`; `crates/actadb/src/query/checkpoint.rs`, `crates/actadb/src/store/query_after.rs`. |
| `Commit` | `Appended { first_position, last_position }` or `Conflict`; `crates/actadb/src/store/commit.rs`. |
| `StoreError` | `Encoding(String)`, `Storage(String)`, `EmptyQuery` or `NoEvents`; `crates/actadb/src/store_error.rs`. |

`EventStore` signatures, from `crates/actadb/src/store/event_store.rs`, `crates/actadb/src/store/query_events.rs`, `crates/actadb/src/store/query_after.rs` and `crates/actadb/src/store/append_events.rs`, respectively:

```rust,ignore
pub fn open(path: &Path) -> Result<EventStore, StoreError>
pub fn query(&self, query: &Query) -> Result<Selection, StoreError>
pub fn query_after(&self, checkpoint: &Checkpoint) -> Result<Selection, StoreError>
pub fn append(
    &self,
    events: Vec<Event>,
    token: Option<ContextToken>,
) -> Result<Commit, StoreError>
```

`open` opens or creates the file and both tables. Other processes can open the same file at the same time, with `EventStore` or with `EventReader` (`crates/actadb/src/store/event_store.rs`).
`query` reads all matching records with their token and their checkpoint in one read transaction (`crates/actadb/src/store/query_events.rs`, `crates/actadb/src/store/read_selection.rs`).
`query_after` reads in the same way the records of the checkpoint's query after the position of the checkpoint, and returns a new token and a new checkpoint (`crates/actadb/src/store/query_after.rs`, `crates/actadb/src/store/read_selection.rs`).
`append` checks an optional token and commits the batch, or returns a conflict without writing (`crates/actadb/src/store/append_events.rs`).

`EventReader` signatures from `crates/actadb/src/reader/event_reader.rs`:

```rust,ignore
pub fn open(path: &Path) -> Result<EventReader, StoreError>
pub fn records_after(
    &self,
    position: u64,
    limit: usize,
) -> Result<Vec<EventRecord>, StoreError>
```

`open` opens an existing file with redb's read-only open, also while a process has it open with `EventStore`; a missing file is a storage error (`crates/actadb/src/reader/event_reader.rs`).
Both use the redb concurrency mode `MultiWriter`, which redb supports on Linux, the Apple platforms and Windows. redb runs one write transaction at a time across all processes that have the file open.
`records_after` reads at most `limit` records strictly after `position`, ordered by position, without an event-type filter (`crates/actadb/src/store/read_records.rs`).
Outside the crate a token cannot be constructed, its fields cannot be read, and it cannot be copied: its fields and constructor are restricted, it implements neither `Clone` nor `Copy`, and its `Debug` output hides its values (`crates/actadb/src/query/context_token.rs`).
The same holds for a checkpoint. `query_after` takes it by reference, so one checkpoint can be used for more than one read (`crates/actadb/src/query/checkpoint.rs`, `crates/actadb/src/store/query_after.rs`).

## Storage file

Both open functions take the caller's path to one redb file; neither supplies a default path (`crates/actadb/src/store/event_store.rs`, `crates/actadb/src/reader/event_reader.rs`).

| Table name | Key type | Value type | Definition |
|---|---|---|---|
| `records` | `u64` | `&[u8]` | `crates/actadb/src/store/records_table.rs` |
| `type_index` | `(&str, u64)` | `()` | `crates/actadb/src/store/type_index_table.rs` |

For each event, the writer inserts the encoded record under its position and inserts `(event_type, position) -> ()` in the index (`crates/actadb/src/store/write_records.rs`).
Both table writes use the single write transaction opened and committed by `append` (`crates/actadb/src/store/append_events.rs`).
For redb's transaction commit and abort semantics, see the [redb write transaction documentation](https://docs.rs/redb/latest/redb/struct.WriteTransaction.html).

## Example of the stored data

Consider one append to an empty store of `GoodsReceived`, `StockReserved`, `GoodsReceived`, with payloads `P1`, `P2`, `P3` and store-assigned time `R` (`crates/actadb/src/store/append_events.rs`, `crates/actadb/src/store/write_records.rs`).
The record values below are shown before postcard encoding, in the field order of `crates/actadb/src/record/event_record.rs`; encoding is in `crates/actadb/src/record/encoding.rs`.

| `records` key | Decoded value: position, recorded_at, event_type, payload |
|---|---|
| `1` | `(1, R, "GoodsReceived", P1)` |
| `2` | `(2, R, "StockReserved", P2)` |
| `3` | `(3, R, "GoodsReceived", P3)` |

| `type_index` key | Value |
|---|---|
| `("GoodsReceived", 1)` | `()` |
| `("GoodsReceived", 3)` | `()` |
| `("StockReserved", 2)` | `()` |

Position-ordered record reads are exercised in `crates/actadb/src/reader/tests_event_reader.rs::reads_all_types_in_position_order`.
For the index's tuple-key ordering by event type and then position, see redb's [key comparison documentation](https://docs.rs/redb/latest/redb/trait.Key.html) and [tuple key implementation](https://docs.rs/crate/redb/latest/source/src/tuple_types.rs).

## Record encoding

`crates/actadb/src/record/encoding.rs` encodes and decodes the record with postcard.
`recorded_at` is milliseconds since the Unix epoch in UTC (`crates/actadb/src/record/event_record.rs`, `crates/actadb/src/store/clock.rs`).
Its four fields occur in this order (`crates/actadb/src/record/event_record.rs`):

| Field | Type | Bytes in the worked example |
|---|---|---|
| `position` | `u64` | `01`: position 1. |
| `recorded_at` | `i64` | `04`: signed recorded time 2. |
| `event_type` | `String` | `01 41`: one byte of text, ASCII `A`. |
| `payload` | `Vec<u8>` | `01 FF`: one payload byte, `FF`. |

The example is `EventRecord { position: 1, recorded_at: 2, event_type: "A".into(), payload: vec![0xFF] }`, with the six bytes `01 04 01 41 01 FF`, fixed by `crates/actadb/src/record/tests_encoding.rs::encoding_matches_the_six_literal_bytes` and decoded by `crates/actadb/src/record/tests_encoding.rs::decoding_the_six_literal_bytes_returns_the_record`.
The store passes payload bytes through without interpreting them (`crates/actadb/src/store/write_records.rs`, `crates/actadb/src/record/encoding.rs`).

## Steps of a query

1. Reject an empty query with `StoreError::EmptyQuery` (`crates/actadb/src/store/query_events.rs`).
2. Begin one read transaction and open `records` (`crates/actadb/src/store/read_selection.rs`).
3. Read the last position from the records table, or 0 when empty (`crates/actadb/src/store/read_records.rs`).
4. Open `type_index`; read the positions for exactly the requested types and sort them by position (`crates/actadb/src/store/read_selection.rs`, `crates/actadb/src/store/read_by_type.rs`).
5. Fetch and decode the records at those positions (`crates/actadb/src/store/read_records.rs`, `crates/actadb/src/record/encoding.rs`).
6. Return those records with a token and a checkpoint, both holding the query and the last position from this transaction (`crates/actadb/src/store/read_selection.rs`, `crates/actadb/src/query/context_token.rs`, `crates/actadb/src/query/checkpoint.rs`).

## Steps of a query after a checkpoint

1. Take the query and the position from the checkpoint (`crates/actadb/src/store/query_after.rs`). A checkpoint comes from a read, so its query is never empty.
2. Run steps 2 to 6 of a query. Step 4 reads only the positions after the position of the checkpoint (`crates/actadb/src/store/read_selection.rs`, `crates/actadb/src/store/read_by_type.rs`).

## Steps of an append

1. Reject an empty event list with `StoreError::NoEvents` (`crates/actadb/src/store/append_events.rs`).
2. Begin one write transaction and open both tables (`crates/actadb/src/store/append_events.rs`).
3. With a token, check the index for a queried type after its position, without decoding records; if found, return `Commit::Conflict` before writing anything (`crates/actadb/src/store/append_events.rs`, `crates/actadb/src/store/read_by_type.rs`).
4. Read the store clock once for `recorded_at`; allocate consecutive positions after the last stored position (`crates/actadb/src/store/clock.rs`, `crates/actadb/src/store/append_events.rs`, `crates/actadb/src/store/write_records.rs`).
5. For each event, encode and insert its record, then insert its type-index entry in that transaction (`crates/actadb/src/store/write_records.rs`, `crates/actadb/src/record/encoding.rs`).
6. Commit the transaction and return `Commit::Appended` with its first and last positions (`crates/actadb/src/store/append_events.rs`).

## Guarantees and their tests

| Guarantee | Test file and function, or coverage gap |
|---|---|
| Positions start at 1 and increase by 1 across appends. | `crates/actadb/src/store/tests_storage.rs::one_write_stores_two_records_in_order_at_time_1000`; `crates/actadb/src/store/tests_storage.rs::a_second_write_continues_at_position_three`. |
| All events of one append are stored together. | **no test** of rollback after a partial write; the guarantee rests on the redb write transaction in `crates/actadb/src/store/append_events.rs` ([redb documentation](https://docs.rs/redb/latest/redb/struct.WriteTransaction.html)). |
| A token conflicts and stores nothing after a new record of a queried type. | `crates/actadb/src/store/tests_append.rs::a_matching_record_after_the_query_conflicts_without_writing`. |
| A token permits append after a record of an unrelated type. | `crates/actadb/src/store/tests_append.rs::an_unrelated_record_after_the_query_allows_append`. |
| Appends at the same time with tokens of the same state store exactly one batch. | `crates/actadb/src/store/tests_append.rs::eight_concurrent_tokens_allow_one_append_and_seven_conflicts`. |
| A query returns only its event types, ordered by position. | `crates/actadb/src/store/tests_query.rs::query_a_returns_positions_one_and_three`; `crates/actadb/src/store/tests_query.rs::query_a_and_c_returns_positions_one_three_and_four`. |
| A query after a checkpoint returns only the records of its event types that were stored after the checkpoint, ordered by position. | `crates/actadb/src/store/tests_query_after.rs::query_after_returns_only_the_later_records_of_its_types`; `crates/actadb/src/store/tests_query_after.rs::query_after_returns_no_records_when_only_another_type_followed`; `crates/actadb/src/store/tests_query_after.rs::query_after_with_two_types_orders_by_position`. |
| Reads in a row, each after the checkpoint of the read before, return every matching record exactly once. | `crates/actadb/src/store/tests_query_after.rs::three_reads_in_a_row_return_every_record_exactly_once`; `crates/actadb/src/store/tests_query_after.rs::a_checkpoint_of_an_empty_store_reads_what_is_stored_later`. |
| The token of a query after a checkpoint permits and refuses an append like the token of a query. | `crates/actadb/src/store/tests_query_after.rs::the_token_of_query_after_allows_an_append_after_an_unrelated_record`; `crates/actadb/src/store/tests_query_after.rs::the_token_of_query_after_conflicts_after_a_matching_record`. |
| A type does not match the beginning of another type. | `crates/actadb/src/store/tests_type_index.rs::type_a_does_not_match_the_prefix_of_type_ab`. |
| Records and index survive closing and reopening. | `crates/actadb/src/store/tests_storage.rs::reopening_keeps_all_three_records`; `crates/actadb/src/store/tests_type_index.rs::reopening_preserves_the_indexed_positions`. |
| An empty query and an empty append are errors. | `crates/actadb/src/store/tests_query.rs::a_query_without_event_types_returns_empty_query`; `crates/actadb/src/store/tests_append.rs::empty_appends_with_and_without_a_token_store_nothing`. |
| Encoded record bytes are fixed. | `crates/actadb/src/record/tests_encoding.rs::encoding_matches_the_six_literal_bytes`. |
| Reader records are position-ordered, and reading leaves file bytes unchanged. | `crates/actadb/src/reader/tests_event_reader.rs::reads_all_types_in_position_order`; `crates/actadb/src/reader/tests_event_reader.rs::reading_leaves_the_storage_bytes_unchanged`. |
| The reader does not create a file. | `crates/actadb/src/reader/tests_event_reader.rs::opening_a_missing_file_fails_without_creating_it`. |
| A reader opens a file beside an open store and returns what the store appends afterwards. | `crates/actadb/src/reader/tests_beside_store.rs::reads_beside_an_open_store`; `crates/actadb/src/reader/tests_beside_store.rs::returns_what_the_store_appends_after_the_reader_was_opened`. |
| Two stores on the same file continue each other's positions. | `crates/actadb/src/store/tests_open.rs::two_stores_on_the_same_file_continue_each_others_positions`. |
| An append of a second process makes the token of an earlier read conflict. | `crates/actadb/src/store/tests_open.rs::an_append_of_a_second_process_makes_the_token_conflict`. |

Run these tests from the workspace root:

```sh
cargo test -p actadb --locked
```
