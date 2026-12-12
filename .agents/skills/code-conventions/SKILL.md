---
name: code-conventions
description: Use for any task that creates or changes files in this repository. Covers the repository layout, the kinds of crates, Rust rules, file rules, example crates, the example application, the interface crate, the .NET binding, the JVM binding, the website, tests, progress output, removing what is no longer needed, commits, and how to end a task. Do not use for how the store works (see $event-store) or for manifests, the public interface and publishing (see $crate-rules).
---

# Code conventions

## Layout

```
actadb/
  AGENTS.md
  .agents/skills/        skills for this repository
  README.md              what ActaDB is, its crates, its examples, build and test, license
  CHANGELOG.md           one entry per released version
  Cargo.toml             one Cargo workspace
  Cargo.lock             committed
  LICENSE-APACHE         text of the Apache License, Version 2.0
  LICENSE-MIT            text of the MIT license
  rust-toolchain.toml    pinned stable toolchain
  clippy.toml            lint settings for tests
  scripts/
    check-structure.py   checks the file rules
  crates/
    actadb/              component crate: query, append, context token, storage
    actadb-inspect/      tool crate: lists the records of a storage file
    actadb-ffi/          interface crate: the library as a native library with a C interface
  bindings/
    dotnet/              the .NET binding
      README.md          what the binding is, how to build, test and use it
      src/ActaDB/        the C# library, with the folder Interop for the native library
      tests/ActaDB.Tests/  the tests of the C# library
    jvm/                 the JVM binding
      README.md          what the binding is, how to build, test and use it
      pom.xml            the Maven project of the Java library
      src/main/java/dev/actadb/  the Java library
      src/test/java/dev/actadb/  the tests of the Java library
  examples/
    unique-email/        example crate: registers every email address only once, in 2 ways
    seat-booking/        example crate: 3 desks book seats on one storage file, every seat only once
      run.sh             starts the 3 desks and the stream of events in one tmux window
    personal-data/       example crate: personal data as a row in an encrypted table, an event holds only its number
    warehouse/           example application: a warehouse app with an HTTP API
      README.md          what the example shows, how to run it, how it is built
      crates/
        providers/       the clock and the identifier source
        warehouse/       the capabilities
        warehouse-http/  the HTTP delivery
  docs/                  the public website of ActaDB, served by GitHub Pages
    style.css            the one stylesheet
    index.html           home: what ActaDB is, why it exists, how to start
    how-it-works.html    the parts of the store in the order in which a request uses them, with a video
    how-it-works.mp4     the video of the page how-it-works.html
    how-it-works.jpg     the picture that the video shows before it plays
    examples.html        the example unique-email and the way to the other examples
    seat-booking.html    the example seat-booking with a video of one run
    seat-booking.mp4     the video of the page seat-booking.html
    seat-booking.jpg     the picture that the video shows before it plays
    personal-data.html   the example personal-data with a video of one run
    personal-data.mp4    the video of the page personal-data.html
    personal-data.jpg    the picture that the video shows before it plays
    insights.html        what was measured and where the limits are, with a video
    insights.mp4         the video of the page insights.html
    insights.jpg         the picture that the video shows before it plays
    dotnet.html          ActaDB for .NET: the NuGet package, with a function that keeps a rule in C# and in F#
    java.html            ActaDB for Java: the package on Maven Central, with a function that keeps a rule in Java, in Kotlin and in Scala
    license.html         the 2 licenses and the terms of a contribution
    llms.txt             what ActaDB is and where its pages are, for LLM agents
    sitemap.xml          the addresses of the pages, for search engines
    robots.txt           allows every crawler and names the sitemap
    preview.jpg          the picture in the link preview of a page without a video
```

There are 5 kinds of crates.

- **Component crates** are libraries without capabilities and without delivery. `actadb` is the only one. A component crate has no knowledge of the domain of an application.
- **Tool crates** are executables that read stored data for a person. `actadb-inspect` is the only one. A tool crate uses the component crate only through its public interface.
- **Interface crates** build the component crate as a native library with a C interface, so that other languages can load it. `actadb-ffi` is the only one. An interface crate uses the component crate only through its public interface and is not published. Its rules are in the section "Interface crate".
- **Example crates** are small programs under `examples/` that show how the library is used and what a way of using it costs. `unique-email`, `seat-booking` and `personal-data` are the example crates. An example crate is not built like an application and is not published. Its rules are in the section "Example crates".
- **The crates of the example application** `warehouse` are under `examples/warehouse/crates/`: `providers`, `warehouse` and `warehouse-http`. Together they show the library in an application with capabilities and an HTTP API. They are not published. Their rules are in the section "Example application".

A further crate is added only when a task names it. A folder or a crate exists only when it holds code. Do not create empty modules or placeholders.

## Rust rules

- Stable toolchain pinned in `rust-toolchain.toml`. Edition 2024.
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `python3 scripts/check-structure.py crates`, `python3 scripts/check-structure.py examples/warehouse/crates` and `cargo test --workspace --locked` pass before a commit.
- No `unwrap` or `expect` outside tests. A technical failure is an `Err` with a typed error. A conflict of an append is a value of the result type, not an error (see `$event-store`).
- `#![forbid(unsafe_code)]` in every crate except `actadb-ffi`. A C interface cannot be written without `unsafe`, so this crate carries `#![deny(unsafe_op_in_unsafe_fn)]` instead.
- Anything that reaches stored data or a caller is produced in a deterministic order. No iteration over `HashMap` or `HashSet` when the order reaches output.
- A new dependency changes only `Cargo.toml` and `Cargo.lock`, gets one sentence in `AGENTS.md` saying what it does, and is named in the task report.
- Public functions carry a short doc comment saying what they compute and what they do not do.
- A folder and its main file may share a name (`query/query.rs`). The module declaration then carries `#[expect(clippy::module_inception, reason = "the main file of a folder carries the folder name")]`. This is the only standing lint exception.

## File rules

These rules are hard. A task that leaves a file over the limit or logic in a declaration file is not done. They apply to the crates under `crates/` and to the crates of the example application under `examples/warehouse/crates/`. The source file of an example crate has its own rules in the section "Example crates".

- Every `.rs` file has at most 200 lines, tests included. Split by concept, never by line count.
- A file holds one type with its implementation, one operation, or one group of tests about one thing. Its name says what is in it.
- `main.rs`, `lib.rs` and every `mod.rs` contain module declarations, `use` statements, attributes and re-exports only. No types, no functions, no constants, no tests.
- No inline `#[cfg(test)] mod tests { … }` in a code file. Tests are separate files named `tests_<topic>.rs` in the folder of the code they test. They are declared as `#[cfg(test)] mod tests_<topic>;` in the `mod.rs` of that folder, or in `main.rs` or `lib.rs` when the folder is `src` itself. One aspect per test file.
- Integration tests live under `crates/<crate>/tests/<name>/main.rs` plus submodules and follow the same limit.
- Everything that a user of the crate does not need is `pub(crate)` or private.

## Example crates

An example crate shows one thing that a reader can run and read in a few minutes.

- It lives in `examples/<name>/` and has exactly one source file, `src/main.rs`. This file holds the whole program: its types, its functions and `main`. It has at most 200 lines.
- It depends on `actadb` only and uses it through its public interface. Another dependency is added only when a task names it.
- Its manifest sets `publish = false` and no `version` (see `$crate-rules`).
- It is run from the root with `cargo run --release -p <name>`. Run this way it ends within a few seconds, so it prints no progress.
- It creates its storage file in the temporary folder of the system and removes it at the end. If the file cannot be removed, the program says so in one line and still ends without an error.
- It has no tests. Its check is its output: the task that adds or changes an example gives the expected output, and the output of the program is compared with it.
- Its folder has a `README.md` that says what the example shows, how to run it and how to read its output.
- `seat-booking` differs in 3 of these rules, because it shows several processes on one storage file and a person types into them. It is started by its script `examples/seat-booking/run.sh` and runs until the person ends it. The script creates the storage file in the temporary folder of the system and removes it at the end, and the program gets the path as an argument. Its check is a run of the program with input from a pipe: the task gives the input and the expected output.
- `personal-data` differs in 2 of these rules, because it keeps personal data in a table beside the events. It also depends on `duckdb`, which keeps the table in an encrypted DuckDB file. It creates this file beside the storage file in the temporary folder of the system and removes both files at the end. Its first build downloads the DuckDB library, and its first run downloads the DuckDB extension `httpfs`.

## Example application

The example application `warehouse` shows ActaDB in an application: commands and queries as capabilities, and HTTP as the delivery.

- It lives in `examples/warehouse/`. Its 3 crates are under `examples/warehouse/crates/`: `providers` holds the clock and the identifier source, `warehouse` holds the capabilities, and `warehouse-http` holds the HTTP delivery.
- `warehouse` uses `actadb` only through its public interface. `warehouse-http` uses `warehouse` and `providers`, and never `actadb`.
- One capability is one folder under `crates/warehouse/src/capabilities/`. A capability imports no other capability, and it declares the events it reads and writes in its own folder.
- A capability that reads keeps what it built from the events between requests: a kept context in `kept_context.rs`, or a kept projection in `kept_projection.rs`, with the checkpoint of its last read. It has its own lock in the type `Warehouse`. A request reads only the events after the checkpoint, and a command holds the lock from the read to the append. Stock Ledger keeps nothing and reads all its events for every request.
- The file rules and the rules for tests of this skill apply to its crates. `python3 scripts/check-structure.py examples/warehouse/crates` checks the file rules.
- Its manifests set `publish = false` and no `version` (see `$crate-rules`).
- It is run from the root with `PORT` and `EVENT_STORE_PATH` set: `cargo run --release -p warehouse-http`. It is a server and runs until it is stopped. It prints one line when it listens and one line when it stops, and no progress in between.
- `examples/warehouse/README.md` says what the example shows, how to run it and how it is built. A task that changes a route, an event, the structure or what a capability keeps changes this README in the same step.

## Interface crate

The crate `actadb-ffi` is the C interface of ActaDB. A binding for another language loads its native library.

- It lives in `crates/actadb-ffi/` and uses `actadb` only through its public interface. A function of the interface adds no rule and no default of its own: it reads what the caller handed over, calls the store and hands the result back.
- Every exported function is named `actadb_` followed by what it does. It is `unsafe extern "C"` and carries a doc comment with a section `# Safety` that says what the caller guarantees.
- A function that can fail returns a status and writes its results to places of the caller. Its body runs inside `guard::run`, so that no panic leaves the library.
- `unsafe` is used only to read what the caller handed over and to hand a result back. Every `unsafe` block has a comment that starts with `SAFETY:` and says why it is sound.
- Names, events and records cross the interface as frames. The functions, the statuses, the frames and the rules for who frees what are described in `crates/actadb-ffi/README.md`. A task that changes one of them changes this README, the .NET binding and the JVM binding in the same step.
- The tests of the crate call the functions of the interface as a caller would. A frame is compared with hand-written bytes.
- The file rules and the rules for tests of this skill apply to it.
- Its manifest sets `publish = false` and no `version` (see `$crate-rules`).

## .NET binding

The folder `bindings/dotnet` holds the .NET binding: the C# library `ActaDB` over the native library of `actadb-ffi`.

- The library is the project `bindings/dotnet/src/ActaDB`, and its tests are the project `bindings/dotnet/tests/ActaDB.Tests`. Both target `net10.0`.
- The public types are in the root of `src/ActaDB`, in the namespace `ActaDB`. They mirror the public interface of the crate `actadb`, with names in the style of .NET. A public type or function is added, renamed or removed only when a task names it.
- Everything that talks to the native library is `internal` and lives in the folder `src/ActaDB/Interop`: the declarations of the native functions, the handles and the frames. The declarations use `LibraryImport`, and a handle is a `SafeHandle`.
- The library adds no rule and no default to the store. A check that the store makes, such as the one for a query without event types, is not repeated in C#.
- One type per file, and the file carries the name of the type. A file has at most 200 lines.
- The library has no dependency besides .NET. Only the test project uses NuGet packages.
- The native library is not committed. `cargo build --release -p actadb-ffi` builds it, and the project of the library copies it from `target/release` to the output folder. Without it the build of the library stops with a message that names this command.
- The tests open real storage files, each test in a folder of its own in the temporary folder of the system, and remove the folder at the end. Their expectations are hand-written, as for the Rust tests.
- `dotnet test bindings/dotnet/tests/ActaDB.Tests` passes before a commit. The folders `bin` and `obj` are not committed.
- `bindings/dotnet/README.md` says what the binding is and how to build, test and use it. A task that changes a public type changes this README in the same step.
- The binding is not published on NuGet. No task packs or pushes a package.

## JVM binding

The folder `bindings/jvm` holds the JVM binding: the Java library `dev.actadb:actadb` over the native library of `actadb-ffi`. Java, Kotlin and Scala applications use the same library.

- The library is one Maven project, `bindings/jvm/pom.xml`. Its code is under `src/main/java/dev/actadb`, and its tests are under `src/test/java/dev/actadb`. Both are compiled for Java 17, and a warning of the compiler stops the build.
- The public types are in the package `dev.actadb`. They mirror the public interface of the crate `actadb`, with names in the style of Java. They are the 10 types that are declared `public`. A public type or method is added, renamed or removed only when a task names it.
- Everything that talks to the native library is in the same package and is not `public`: the declarations of the native functions in `NativeMethods`, a pointer of the native library in `NativePointer`, the results of the native library in `RawSelection` and `RawCommit`, and the frames in `Frames`. Java has no visibility between one package and the whole program, so these types share the package of the public types.
- The native functions are called through JNA with direct mapping, and a length is a `long`, so the library needs a 64-bit JVM. JNA is the only dependency of the library. Only the tests use JUnit.
- A pointer that the native library handed out is held by one `NativePointer`, which gives it back once: when the store or the reader is closed, or when the token or the checkpoint is no longer referenced.
- The library adds no rule and no default to the store. A check that the store makes, such as the one for a query without event types, is not repeated in Java.
- One top-level type per file, and the file carries the name of the type. A file has at most 200 lines.
- The native library is not committed. `cargo build --release -p actadb-ffi` builds it, and the tests load it from `target/release`. Without it the tests fail with a message that names this command.
- The tests open real storage files, each test in a folder of its own in the temporary folder of the system, and remove the folder at the end. Their expectations are hand-written, as for the Rust tests.
- `mvn -f bindings/jvm/pom.xml verify` passes before a commit. The folder `bindings/jvm/target` is not committed.
- `bindings/jvm/README.md` says what the binding is and how to build, test and use it. A task that changes a public type changes this README in the same step.
- The binding is built to be published on Maven Central as `dev.actadb:actadb`. `pom.xml` carries what Maven Central requires: the description, the address of the website, both licenses, the developer and the repository. A task changes the version in `pom.xml` only when the prompt gives the new version.
- A release is built with the profile `release` of `pom.xml`: `mvn -f bindings/jvm/pom.xml -P release verify`. The profile puts the native libraries of the 5 platforms into the jar, each in the folder in which JNA looks for it, and both license texts and the third-party notices under `META-INF`. It runs the tests against the native library in the content of the jar, builds the sources jar and the Javadoc jar, and signs. The native libraries and the notices are the ones that are staged for the NuGet package, in `target/nuget/<platform>/native/` and in `target/nuget-notices/`. Without them the build stops with a message.
- Only the human publishes: `mvn -f bindings/jvm/pom.xml -P release deploy` signs with his key and uploads to Maven Central, and he publishes the upload there. A task runs `mvn deploy` only when the prompt asks for it, and only with `-Dgpg.skip=true -Dcentral.skipUpload=true`, which signs nothing and uploads nothing. No task runs `mvn install`.

## Website

The folder `docs/` is the public website of ActaDB. GitHub Pages serves it from the branch `main`. It is not a place for design documents.

- The website is static: HTML pages and one stylesheet, `docs/style.css`. It has no build step, no script and no framework.
- The website presents ActaDB as an embedded event store that is written in Rust and available for Rust, .NET and Java. The home page and the footer of every page say so. Code for .NET is shown in 2 places: in the tab .NET of the section "Get Started" of the home page, and on the page `dotnet.html`. Code for Java is shown in the tab Java of the same section and on the page `java.html`, which also shows Kotlin and Scala, because they use the Java package. Every other page shows its code in Rust.
- Tabs work without a script. A group of tabs is an element with the class `tabs` that holds one radio input and one label per tab, followed by one element with the class `panel` per tab. `docs/style.css` shows the panel of the checked input and hides the others. The content of every panel is in the HTML of the page.
- Beside the pages, `docs/` holds 3 files for search engines and LLM agents: `llms.txt`, `sitemap.xml` and `robots.txt`. They carry the full address of the website. A task that adds, removes or renames a page changes `llms.txt` and `sitemap.xml` in the same step.
- A page loads nothing from another host: no font, no stylesheet, no script and no image. A link to another site is an `<a>` element.
- A page can show a video. The video is an MP4 file under `docs/`, with a picture of the same name that is shown before it plays. The page shows it with a `<video>` element with controls, and the video does not load or play before the reader starts it. A task does not create or change a video. It copies the files that the prompt gives.
- Links between the pages are relative, so the website works under any address.
- The address of the website is `actadb.dev`. The file `docs/CNAME` holds this address for GitHub Pages and contains nothing else.
- The head of every page carries a canonical link with the full address of the page, and a link with `rel="describedby"` to `llms.txt`.
- The head of every page carries 6 Open Graph tags, so that a link to the page shows a preview on other sites: `og:type`, `og:site_name`, `og:title`, `og:description`, `og:url` and `og:image`. The title and the description are the same as in the `<title>` element and in the description of the page, and the address is the one of the canonical link. The image is the picture of the video of the page, or `preview.jpg` for a page without a video. It is given with the full address.
- The website uses 3 colors, defined once at the top of `docs/style.css`: lemon `#F6D906`, night `#121212` and lavender `#8B3DFF`. White is used for text on dark surfaces and as the background of the text.
- The texts of the website are written in the first person, in the voice of the author. A task copies the text it is given and does not correct, shorten or reword it. A text changes only when a task gives the new text.
- Code that a page shows from this repository is the same as in the repository. A task that changes this code changes the page in the same step.
- A number on the website was measured. A task does not add or change a number unless the task gives it.
- The footer of every page starts with the same 2 sentences that say what ActaDB is. They name Event Sourcing, Rust, .NET and Java, the Dynamic Consistency Boundary (DCB) and Command Context Consistency (CCC), so that a search for these terms finds the website.
- The footer of every page carries the date of the last change of the website, as `Last update:` followed by day, month and year. A task that changes a file under `docs/` sets this date in the footer of all 9 pages. The prompt gives the date.
- The file rules above do not apply to `docs/`.

## Tests

- Expected values are written by hand. Code never produces an expectation and never rewrites one.
- If a test disagrees with a hand-written expectation, the task ends with a report. The expectation changes only after a human confirms it.
- Every case of a result type has a test. Every guarantee of the store has a test (see `$event-store`).
- A test names what it checks in its function name. It uses the smallest input that shows the behaviour.

## Progress output

- Every process that runs longer than a few seconds prints, at a fixed interval, the phase it is in, how far it is within the phase, and the elapsed time.
- A step that cannot report progress is split until it can.
- A tool that waits for new records prints one line when it starts to wait: the phase, the number of records so far and the elapsed time. While it waits it prints the records as they are stored and no further progress line.

## Removing what is no longer needed

- A file, a function, a crate, a setting or a dependency that is no longer used is removed in the same task that makes it unused.
- Nothing is kept beside its replacement.
- What was removed is named in the task report.

## Commits

- One logical change per commit. Subject in imperative mood, under 70 characters.
- The body says what was verified and how (the commands that were run), and what is knowingly incomplete.
- No build output and no data files are committed.

## Ending a task

Every task ends with 3 short lists:

1. What was done (files).
2. What was verified (exact commands and their result).
3. What was not done or is left open.

If a prompt, a skill and the code disagree, that conflict is the first line of the report.
