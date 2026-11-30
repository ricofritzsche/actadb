# Changelog

The released versions of `actadb` and `actadb-inspect`. Both crates share one version number.

## 0.1.0

The first release.

- `actadb` is an embedded, append-only event store in one file. `query` reads the events of the given event types, and `append` stores new events. An append can carry the token of a read. The store then refuses it when an event of the queried types was stored after that read. `query_after` reads only the events after the checkpoint of an earlier read. Several processes on one machine can open the same storage file at the same time.
- `actadb-inspect` lists the records of a storage file, one line per record, also while an application has the file open. With `--follow` it stays open and prints every new record.
