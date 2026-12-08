# ActaDB for .NET

The .NET binding of ActaDB. It is a small C# library over the Rust library: the store is the same code and writes the same storage file. A .NET application and a Rust application can open one storage file at the same time, and [`actadb-inspect`](../../crates/actadb-inspect/README.md) lists what a .NET application stored.

The binding is not on NuGet yet. It is built from this repository.

## Build and test

You need the Rust toolchain of this repository and the .NET SDK, version 10 or newer. Both commands run from the root of the repository. The first one builds the native library, the second one builds the C# library and runs its tests.

```sh
cargo build --release -p actadb-ffi
dotnet test bindings/dotnet/tests/ActaDB.Tests
```

The tests use xUnit, which is downloaded on the first run.

## Use it

An application references the project of the library. The native library is copied to the output folder of the application with the build.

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

`src/ActaDB` holds the C# library. Its public types are in the root of the folder, one type per file. The folder `Interop` holds what talks to the native library: the declarations of its functions, the handles, and the frames in which names, events and records cross the border. The native library and its interface are described in the README of the crate [`actadb-ffi`](../../crates/actadb-ffi/README.md).

`tests/ActaDB.Tests` holds the tests. They open real storage files in the temporary folder of the system.
