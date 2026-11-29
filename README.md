# ActaDB

ActaDB is an embedded event store for Rust. It keeps events in one sequence in one storage file and never changes or removes a stored event. It has 2 functions: query and append. A query can continue after the checkpoint of an earlier read, so that a caller reads only what is new. An append can carry the condition that what was read still holds.

The website explains how the store works, shows an example and says what was measured: [ricofritzsche.github.io/actadb](https://ricofritzsche.github.io/actadb/).

## The name

*Acta* is Latin for "things that have been done". In ancient Rome the *Acta Diurna* were the daily public notices of what had happened in the city, posted in places such as the Forum. ActaDB keeps this kind of record for an application: what happened, in the order it happened.

## Crates

| Crate | Kind | Content |
|---|---|---|
| [`actadb`](crates/actadb/README.md) | Library | The store, with an example of its use |
| [`actadb-inspect`](crates/actadb-inspect/README.md) | Command | Lists the records of a storage file |

## Examples

| Example | Shows |
|---|---|
| [`unique-email`](examples/unique-email/README.md) | Every email address is registered only once: first with a full read for every request, then with kept addresses and a read of only what is new |
| [`warehouse`](examples/warehouse/README.md) | An application on the stock of a warehouse, with 5 commands, 2 queries and an HTTP API. Four commands and the stock levels keep what they built from the events and read only what is new. The stock ledger reads all its events for every request |

`unique-email` is one program in one file. `warehouse` is an application in 3 crates. Both are run from the root, and their READMEs give the command.

## Build and test

The toolchain is pinned in `rust-toolchain.toml`. These commands run from the root:

```sh
cargo build --workspace --locked
cargo test --workspace --locked
```

## License

ActaDB is licensed under either of these, at your option:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

A contribution that you submit for inclusion in ActaDB is licensed in the same way, without additional terms, unless you state otherwise.
