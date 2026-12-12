# ActaDB

ActaDB is an embedded event store for Rust. It keeps events in one sequence in one storage file and never changes or removes a stored event. It has 2 functions: query and append. A query can continue after the checkpoint of an earlier read, so that a caller reads only what is new. An append can carry the condition that what was read still holds.

The website explains how the store works, shows an example and says what was measured: [actadb.dev](https://actadb.dev/).

## The name

*Acta* is Latin for "things that have been done". In ancient Rome the *Acta Diurna* were the daily public notices of what had happened in the city, posted in places such as the Forum. ActaDB keeps this kind of record for an application: what happened, in the order it was stored.

## Crates

| Crate | Kind | Content |
|---|---|---|
| [`actadb`](crates/actadb/README.md) | Library | The store, with an example of its use |
| [`actadb-inspect`](crates/actadb-inspect/README.md) | Command | Lists the records of a storage file |
| [`actadb-ffi`](crates/actadb-ffi/README.md) | Native library | The store with a C interface, for bindings to other languages. It is not published |

## Bindings

| Binding | Content |
|---|---|
| [.NET](bindings/dotnet/README.md) | The C# library `ActaDB` over `actadb-ffi` |
| [JVM](bindings/jvm/README.md) | The Java library `dev.actadb:actadb` over `actadb-ffi`, for Java, Kotlin and Scala. It is built from this repository and is not on Maven Central yet |

## Examples

| Example | Shows |
|---|---|
| [`unique-email`](examples/unique-email/README.md) | Every email address is registered only once: first with a full read for every request, then with kept addresses and a read of only what is new |
| [`seat-booking`](examples/seat-booking/README.md) | 3 desks book seats at the same time, each as its own process on the same storage file. Every seat is booked only once, and a fourth pane shows every event as it is stored |
| [`personal-data`](examples/personal-data/README.md) | Personal data that can be erased: it is a row in a table of an encrypted DuckDB file, and an event holds only the number of this row. An erasure deletes the row, and the events stay as they are |
| [`warehouse`](examples/warehouse/README.md) | A warehouse app with an HTTP API: receive goods, reserve them for an order, issue them and count stock. It shows how an application with several commands and queries is built on ActaDB |

`unique-email`, `seat-booking` and `personal-data` are one program in one file each. `warehouse` is an application in 3 crates. All are run from the root, and their READMEs give the command.

## Build and test

The toolchain is pinned in `rust-toolchain.toml`. These commands run from the root:

```sh
cargo build --workspace --locked
cargo test --workspace --locked
```

The .NET binding also needs the .NET SDK, version 10 or newer. Its README gives the commands that build the native library and run the tests of the binding.

The JVM binding also needs a JDK, version 17 or newer, and Maven. Its README gives the commands that build the native library and run the tests of the binding.

## License

ActaDB is licensed under either of these, at your option:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

A contribution that you submit for inclusion in ActaDB is licensed in the same way, without additional terms, unless you state otherwise.
