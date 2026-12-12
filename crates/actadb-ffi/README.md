# actadb-ffi

The C interface of ActaDB. This crate builds the library `actadb` as a native library that other languages load: `libactadb_ffi.so` on Linux, `libactadb_ffi.dylib` on macOS and `actadb_ffi.dll` on Windows. The .NET binding in [`bindings/dotnet`](../../bindings/dotnet/README.md) and the JVM binding in [`bindings/jvm`](../../bindings/jvm/README.md) are built on it.

The crate adds nothing to the store. Every function hands its work to the public interface of `actadb`. It is not published on crates.io.

## Build

This command works inside the repository and writes the native library to `target/release`:

```sh
cargo build --release -p actadb-ffi
```

## Functions

Every function that can fail returns a status. Results are written to places that the caller provides.

| Function | What it does |
|---|---|
| `actadb_store_open(path, path_length, out_store)` | Opens or creates a storage file and writes the handle of the store. |
| `actadb_store_close(store)` | Closes a store. |
| `actadb_store_query(store, names, names_length, out_selection)` | Reads the events of the named event types and writes the records, a token and a checkpoint. |
| `actadb_store_query_after(store, checkpoint, out_selection)` | Reads the events that were stored after a checkpoint and writes the same kind of result. |
| `actadb_store_append(store, events, events_length, token, out_commit)` | Stores events, with a token as the condition or with a null pointer for no condition. |
| `actadb_reader_open(path, path_length, out_reader)` | Opens an existing storage file read-only and writes the handle of the reader. |
| `actadb_reader_records_after(reader, position, limit, out_records, out_records_length)` | Reads at most `limit` records after a position, without a filter by event type. |
| `actadb_reader_close(reader)` | Closes a reader. |
| `actadb_buffer_free(pointer, length)` | Frees a records frame. |
| `actadb_token_free(token)` | Frees a token that no append took. |
| `actadb_checkpoint_free(checkpoint)` | Frees a checkpoint. |
| `actadb_last_error_message(buffer, capacity)` | Copies the message of the last failure of the calling thread. |

A path is UTF-8 text, given as a pointer and a length in bytes, without a terminating zero.

## Status

| Status | Meaning |
|---|---|
| 0 | The function did its work. |
| 1 | A record could not be encoded or decoded. |
| 2 | The storage file could not be read or written. |
| 3 | A query named no event type. |
| 4 | An append held no event. |
| 5 | An input was invalid: a null pointer, a frame that is cut off, or a text that is not UTF-8. |
| 6 | The library panicked. The panic does not leave the library. |

A conflict of an append is not a failure. The append returns status 0 and writes a commit of the kind conflict.

After every status except 0, `actadb_last_error_message` returns the message for the calling thread. It copies at most `capacity` bytes of UTF-8 text and returns the length of the whole message, so a caller asks for the length first with a capacity of 0.

## Frames

Variable data crosses the interface as one block of bytes, a frame. A field is its length as 4 bytes, followed by that many bytes. All numbers are little-endian.

| Frame | Direction | Content |
|---|---|---|
| Names | Caller to library | One field per event type name, as UTF-8 text. |
| Events | Caller to library | Per event a field with its type as UTF-8 text and a field with its payload. |
| Records | Library to caller | Per record its position as 8 bytes, its recorded time as 8 bytes, a field with its type and a field with its payload. |

A record with position 1, recorded time 2, the type `A` and the payload `FF` is these 26 bytes:

```text
01 00 00 00 00 00 00 00   02 00 00 00 00 00 00 00   01 00 00 00 41   01 00 00 00 FF
```

## Results of a query and of an append

A query writes one `RawSelection`:

```c
struct RawSelection {
    uint8_t *records;        /* a records frame */
    size_t   records_length;
    void    *token;          /* for one append */
    void    *checkpoint;     /* for actadb_store_query_after */
};
```

An append writes one `RawCommit`:

```c
struct RawCommit {
    int32_t  kind;           /* 0: appended, 1: conflict */
    uint64_t first_position; /* 0 for a conflict */
    uint64_t last_position;  /* 0 for a conflict */
};
```

## Who frees what

- The caller frees the records frame of every query and of every `actadb_reader_records_after` with `actadb_buffer_free`, with the pointer and the length it received.
- A token serves one append. `actadb_store_append` consumes the token in every case, also when it returns a failure. The caller must not use or free it afterwards. A token that is never handed to an append is freed with `actadb_token_free`.
- A checkpoint is not consumed by `actadb_store_query_after` and can be used for more than one read. The caller frees it with `actadb_checkpoint_free`.
- A store and a reader are closed with their close function. Tokens, checkpoints and frames stay valid after that and are still freed by the caller.
- Every free and close function ignores a null pointer.

## Threads

A store, a reader and a checkpoint can be used from several threads at the same time. A token can be handed from one thread to another. A close or free function must not run while another call uses the same handle.

## Tests

The tests call the functions of the interface as a caller would and check the frames against hand-written bytes. They run from the root of the repository:

```sh
cargo test -p actadb-ffi --locked
```
