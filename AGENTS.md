# actadb

ActaDB is an embedded event store, built as a Rust library. It keeps events in one sequence in one storage file and never changes or removes a stored event. It has 2 functions: query and append. A query can continue after the checkpoint of an earlier read. An append can carry the condition that what was read still holds.

- `crates/` holds the Cargo workspace: the component crate `actadb`, which is the library, the tool crate `actadb-inspect`, and the interface crate `actadb-ffi`, which builds the library as a native library with a C interface for other languages. A crate is added when its part starts, not before.
- `bindings/` holds the bindings for other languages. `bindings/dotnet` is the .NET binding: the C# library `ActaDB` over the native library of `actadb-ffi`, with its tests. It is not published on NuGet. `bindings/jvm` is the JVM binding: the Java library `dev.actadb:actadb` over the same native library, with its tests, for Java, Kotlin and Scala. It is built to be published on Maven Central as `dev.actadb:actadb`.
- `examples/` holds the examples of the workspace. They are not published. `unique-email`, `seat-booking` and `personal-data` are example crates: small programs that show how the library is used. `warehouse` is the example application: a warehouse app with 5 commands, 2 queries and an HTTP API, in 3 crates under `examples/warehouse/crates/`.
- `docs/` holds the public website of ActaDB, served by GitHub Pages: static HTML pages with one stylesheet, and 3 files for search engines and LLM agents. It is not a place for design documents.
- The library is built to be published on crates.io under the name `actadb`. `$crate-rules` holds the rules for that.
- The design documents are kept outside this repository for now. A task prompt carries what the task needs.

## Skills in this repository

- `$event-store`: how the store is built. Record, query, context token, checkpoint, conditional append, storage, and the tests of its guarantees.
- `$crate-rules`: the rules for a crate that is published on crates.io. Manifest, dependencies, content of the package, public interface and versions, the README of a published crate, publishing, releases.
- `$code-conventions`: repository layout, Rust rules, file rules, example crates, the example application, the interface crate, the .NET binding, the JVM binding, the website, tests, progress output, commits, and how to end a task.

## Rules that apply everywhere

- The task prompt and the skills win over code. If a prompt, a skill and the code disagree, stop and report the conflict. Do not silently change any side.
- Nothing enters the product that the task does not ask for. A missing feature is a report to the human, not an addition.
- Placement is named in every task: which crate, which folder and which file a rule, a default or a rejection goes into. If a task leaves placement open, ask before writing code.
- Hand-written expectations are the oracle. Code never writes or updates an expected value.
- Every process that runs longer than a few seconds reports its phase, its progress within the phase and the elapsed time while it runs. A silent long-running process is a defect.
- Nothing is kept that is no longer needed. A tool, a crate, a file or a setting that is no longer used is removed in the same task, not left beside its replacement.
- Work in the smallest step that produces a testable result. One goal per task. End every task with what was done, which commands were run, and what was left out.
- These words are not used as names or architecture terms: decide and its derivatives, service, manager, repository, helper, util, and the suffix Outcome. Use compute, calculate, evaluate, resolve, or the name of the operation.
- Only the human publishes. No task runs `cargo publish` without `--dry-run`, and no task runs `mvn deploy` without `-Dgpg.skip=true -Dcentral.skipUpload=true`, which signs nothing and uploads nothing. No task runs `cargo login`, `cargo yank`, `cargo owner` or `dotnet nuget push`.

## Before a commit

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
python3 scripts/check-structure.py crates
python3 scripts/check-structure.py examples/warehouse/crates
cargo test --workspace --locked
cargo build --release -p actadb-ffi
dotnet test bindings/dotnet/tests/ActaDB.Tests
mvn -f bindings/jvm/pom.xml verify
```

## Dependencies

One sentence per external crate, saying what it does for this repository. A new dependency is added here in the same task.

- `serde` derives serialization and deserialization for stored event records, and in the example application for the payloads of its events and of its HTTP delivery.
- `postcard` encodes and decodes stored event records as bytes.
- `redb` persists encoded event records and their type index in transactional tables.
- `tempfile` provides temporary directories for the tests of the store, of the interface crate and of the example application.
- `rmp-serde` decodes payloads as MessagePack for the inspection of a storage file, and encodes and decodes the event payloads of the example application as MessagePack maps with field names.
- `serde_json` renders decoded payloads as compact JSON for the inspection of a storage file, with the fields of a map in their stored order.
- `axum` translates HTTP requests and responses and serves the routes of the example application.
- `tokio` runs the HTTP server of the example application, its network listener and its asynchronous delivery tests.
- `tower` sends requests directly to the router in the delivery tests of the example application.
- `uuid` creates random version 4 identifiers through the identifier source of the example application.
- `duckdb` keeps the table with the personal data of the example crate `personal-data` in an encrypted DuckDB file. Its build downloads the DuckDB library.
- `xunit`, `xunit.runner.visualstudio` and `Microsoft.NET.Test.Sdk` are NuGet packages that run the tests of the .NET binding. The C# library itself has no dependency besides .NET.
- `jna` loads the native library of `actadb-ffi` into the JVM and calls its functions. It is the only dependency of the Java library of the JVM binding.
- `junit-jupiter` runs the tests of the JVM binding.
- The Maven plugins `maven-enforcer-plugin`, `maven-source-plugin`, `maven-javadoc-plugin`, `maven-gpg-plugin` and `central-publishing-maven-plugin` build a release of the JVM binding: they check that the native libraries are staged, build the sources jar and the Javadoc jar, sign, and upload to Maven Central.
