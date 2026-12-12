# ActaDB for .NET

The .NET binding of ActaDB is a small C# library over the Rust library. A .NET application and a Rust application can open the same storage file at the same time. The [`actadb-inspect`](https://crates.io/crates/actadb-inspect) tool lists the stored events.

## Install

ActaDB targets .NET 10. If your NuGet feed carries ActaDB, add it to your project with this command.

```sh
dotnet add package ActaDB --version 0.1.0
```

| Platform | Runtime identifiers |
|---|---|
| Windows | `win-x64` |
| macOS | `osx-arm64`, `osx-x64` |
| Linux with glibc 2.34 or later | `linux-arm64`, `linux-x64` |

## License

ActaDB is available under your choice of the MIT License or Apache License 2.0. The NuGet package includes both license texts and a `licenses/` directory with the Rust dependencies’ license and attribution files.

## Build and test

You need the Rust toolchain of this repository and the .NET SDK, version 10 or newer. Both commands run from the root of the repository. The first one builds the native library, the second one builds the C# library and runs its tests.

```sh
cargo build --release -p actadb-ffi
dotnet test bindings/dotnet/tests/ActaDB.Tests
```

The tests use xUnit, which is downloaded on the first run.

## Use it

To use a local checkout, reference the project of the library. The build copies the native library for the build host to the application output.

```xml
<ItemGroup>
  <ProjectReference Include="path/to/actadb/bindings/dotnet/src/ActaDB/ActaDB.csproj" />
</ItemGroup>
```

The function `ClaimName` stores a name only if no one has claimed it before.

```csharp
using System.Text;
using ActaDB;

using var store = EventStore.Open("events.redb");
Console.WriteLine($"first call: {ClaimName(store, "ada")}");
Console.WriteLine($"second call: {ClaimName(store, "ada")}");

static string ClaimName(EventStore store, string name)
{
    var query = Query.EventTypes("NameClaimed");
    for (var attempt = 1; attempt <= 3; attempt++)
    {
        var selection = store.Query(query);
        if (selection.Records.Any(record => Encoding.UTF8.GetString(record.Payload) == name))
        {
            return "Taken";
        }

        var claimed = new Event("NameClaimed", Encoding.UTF8.GetBytes(name));
        if (store.Append([claimed], selection.Token) is Commit.Appended)
        {
            return "Claimed";
        }
    }

    return "NotProcessed";
}
```

The first run prints `Claimed` and `Taken`. Every later run prints `Taken` twice, because `events.redb` still holds the name.

## Interface

The namespace is `ActaDB`. The types and functions are those of the Rust library.

| Rust | C# |
|---|---|
| `EventStore::open(path)` | `EventStore.Open(path)` |
| `Query::event_types([...])` | `Query.EventTypes(...)` |
| `store.query(&query)` | `store.Query(query)` |
| `store.query_after(&checkpoint)` | `store.QueryAfter(checkpoint)` |
| `store.append(events, token)` | `store.Append(events, token)` |
| `Commit::Appended { .. }`, `Commit::Conflict` | `Commit.Appended`, `Commit.Conflict` |
| `EventReader::open(path)` | `EventReader.Open(path)` |
| `reader.records_after(position, limit)` | `reader.RecordsAfter(position, limit)` |

A few things are specific to .NET:

- A position and a recorded time are a `long`.
- A token serves one append, as in Rust. A second append with the same token throws an `InvalidOperationException`.
- A conflict is a value, `Commit.Conflict`, and not an exception.
- A query without event types and an append without events throw an `ArgumentException`. A failure of the storage file throws a `StoreException` with the message of the store.
- One `EventStore` can be used from several threads at the same time. An application opens it once and shares it.
- `EventStore` and `EventReader` are closed with `Dispose`. An application closes its store when it stops. A storage file that was not closed is repaired by the next `EventStore.Open`, and until then `EventReader.Open` and `actadb-inspect` refuse it.

## How it is built

`src/ActaDB` holds the C# library. Its public types are in the root of the folder, one type per file. The folder `Interop` holds the native calls, handles, and frames. The [`actadb-ffi` README](https://github.com/ricofritzsche/actadb/blob/binding/dotnet/crates/actadb-ffi/README.md) describes the native library and its interface.

`tests/ActaDB.Tests` holds the tests. They open real storage files in the temporary folder of the system.
