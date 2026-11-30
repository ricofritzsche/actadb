# actadb-inspect

`actadb-inspect` lists the records of an ActaDB storage file, one line per record. It opens the file with the read-only reader of `actadb` and does not change it. It also reads a file that an application has open. It knows no event type.

## Install

This command installs the tool from crates.io:

```sh
cargo install actadb-inspect
```

Inside the repository it runs without an install, with `cargo run -p actadb-inspect --` in place of `actadb-inspect`.

## Use

The command takes the path of the storage file:

```sh
actadb-inspect ./events.redb
```

With `--follow` it stays open after the last record and prints every new record that an application stores, until you stop it:

```sh
actadb-inspect ./events.redb --follow
```

When it has printed the records that were there, it writes `phase=follow records=<count> elapsed=<seconds>s` to standard error and waits.

Each line has 4 values separated by tabs: `position`, `recorded_at` as a number, the event type, and the payload as text. A payload that is valid MessagePack is shown as compact JSON, with the fields of a map in their stored order. A payload that is not MessagePack but is text is shown as `text:` followed by the text. Text means valid UTF-8 with at least one character and without a control character. Any other payload is shown as `hex:` followed by its bytes in lower-case hex. A payload of a single ASCII character is valid MessagePack and is shown as its number. Without `--follow` the command prints `records=<number>` to standard error at the end.

## Exit codes

| Code | Meaning |
|---|---|
| 0 | The records are listed. |
| 1 | The file cannot be read. The reason is printed to standard error as `inspect_failed error=<error>`. |
| 2 | The command was called without a path, with more than one path, or with another option than `--follow`. |

## State of the storage file

| Situation | Result |
|---|---|
| The file was closed cleanly | The records are listed |
| One or more processes have the file open with `EventStore` | The records are listed, up to the last append at that moment |
| The process that wrote the file was killed without a clean stop | Exit code 1: the file needs a repair, which a read-only open cannot do |

After such a kill, opening the file once with `EventStore::open` and closing it cleanly makes the records readable again.
