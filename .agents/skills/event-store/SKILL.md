---
name: event-store
description: Use for every change to the crate `actadb`, and whenever you write or review code that touches the record, the query, the context token, the checkpoint, the append, the reader or the storage. Do not use for manifests, versions and publishing (see $crate-rules).
---

# How the store is built

The store keeps events in one sequence and never changes or removes a stored event. It has 2 functions: query and append. The query has a second form, `query_after`, which reads only the records after the checkpoint of an earlier read. A caller appends its events only if what it read still holds. This skill says how the store is built so that this guarantee is kept.

## The model

| Thing | Meaning |
|---|---|
| Record | What the store keeps: `position` and `recorded_at` set by the store, `type` and `payload` set by the caller |
| Query | The event types a caller wants to read |
| Selection | What a read returns: the matching records ordered by position, a context token and a checkpoint |
| Context token | An opaque value that carries the query and the last position in the store at the time of reading. One append uses it up |
| Checkpoint | An opaque value that carries the query and the last position in the store at the time of reading. The caller keeps it and hands it to `query_after` |
| Commit | What an append returns: `Commit::Appended` or `Commit::Conflict` |

An append with a token stores the events only if no record matching the query of the token exists after the position of the token. Otherwise nothing is stored and the append returns `Commit::Conflict`. An append without a token stores the events without a condition.

A read after a checkpoint returns the records that match the query of the checkpoint and have a position after the position of the checkpoint. It returns a new token and a new checkpoint. A caller that keeps what it has built from the records reads only what is new this way. The store keeps nothing for a caller: what the caller has built and the checkpoint stay with the caller.

## Inside the crate

1. The crate offers query and append and nothing else that changes data. There is no function to update or delete a record.
2. The context token is a type whose fields are private to the crate. Code outside the crate cannot create one, read its fields or change it. It is not `Clone`, so one token serves one append. Its `Debug` output shows no value.
3. A query reads the matching records and the last position of the store in one read transaction, so the token and the records belong to the same state.
4. An append with a token runs the check and the write in one write transaction. The check asks the index by event type and decodes no record.
5. Positions start at 1 and increase by 1 per record. All events of one append get consecutive positions.
6. `recorded_at` is set by the store inside the append.
7. The record (`position`, `recorded_at`, `type`, payload bytes) is encoded with postcard. The store does not read the payload.
8. The storage engine is redb. Its types do not appear in the public interface of the crate.
9. The crate has no knowledge of a domain: no event type, no rule and no name of an application appears in it.
10. A second table indexes every record by event type and position. A query and the conflict check read through this index and never scan all records. The index entry is written in the same transaction as its record.
11. `EventReader` opens a storage file read-only and lists its records in the order of their positions. It is for tools that show stored data to a person. It also opens a file that a process has open as a store, and a later read returns what that process has stored since.
12. The checkpoint is a type whose fields are private to the crate. Code outside the crate cannot create one, read its fields or change it. It is not `Clone`. Its `Debug` output shows no value. A read takes it by reference, so one checkpoint serves any number of reads.
13. `query` and `query_after` run the same read, the function `read_selection`: the matching records after a position and the last position of the store, in one read transaction. `query` starts at position 0, `query_after` at the position of the checkpoint. The token and the checkpoint of a read carry the same query and the same position.
14. The store keeps no state for a caller. It stores no checkpoint and nothing that a caller has built from records.
15. The store and the reader open the file in the redb concurrency mode `MultiWriter`: several processes open the same file as a store at the same time, and other processes read it with `EventReader`. redb runs one write transaction at a time across all processes, so the positions and the condition of an append hold across processes.

## Public interface

`lib.rs` re-exports these items and nothing else:

| Item | Content |
|---|---|
| `EventStore` | `open`, `query`, `query_after`, `append` |
| `EventReader` | `open`, `records_after` |
| `Query`, `Selection`, `ContextToken`, `Checkpoint` | What a caller hands to a read and what it gets back |
| `Event`, `EventRecord` | What a caller appends and what the store keeps |
| `Commit` | The result of an append |
| `StoreError` | A technical failure or an invalid request |

A conflict is a normal result, not an error. `Err` is for technical failure. A change to one of these items follows `$crate-rules`.

## Tests

- Every guarantee of the store has a test, in the folder of the code it tests.
- The store has tests for both cases of an append with a token: no matching record after the position, and a matching record after the position.
- `query_after` has tests for: only the later records of its types, no records when only another type followed, reads in a row, a checkpoint of an empty store, the order with 2 types, and both cases of an append with its token.
- The reader has a test that it opens a file beside an open store and returns a later append. The store has a test that 2 stores on the same file continue each other's positions, and a test with a second process: an append of that process makes the token of an earlier read conflict.
- A test that needs a storage file creates it in a temporary directory.

## Review checklist

Flag any of these:

- A function that updates or removes a stored record.
- A way to create, copy or read a context token outside the crate.
- A way to create, copy or read a checkpoint outside the crate.
- `query` or `query_after` reading in another way than through `read_selection`.
- State for a caller kept by the store.
- The check and the write of an append in 2 transactions.
- A query or a conflict check that reads all records instead of the type index.
- The payload read or decoded by the store.
- The store or the reader opening the file in another concurrency mode than `MultiWriter`.
- Domain names inside the crate, or redb types in its public interface.
