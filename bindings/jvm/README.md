# ActaDB for the JVM

The JVM binding of ActaDB is a small Java library over the Rust library. Java, Kotlin and Scala applications use the same library. A JVM application and a Rust application can open the same storage file at the same time. The [`actadb-inspect`](https://crates.io/crates/actadb-inspect) tool lists the stored events.

## Install

ActaDB needs Java 17 or newer and a 64-bit JVM. If Maven Central carries ActaDB, add it to your project. The package brings JNA and the native library with it.

With Maven:

```xml
<dependency>
  <groupId>dev.actadb</groupId>
  <artifactId>actadb</artifactId>
  <version>0.1.0</version>
</dependency>
```

With Gradle:

```kotlin
implementation("dev.actadb:actadb:0.1.0")
```

With sbt:

```scala
libraryDependencies += "dev.actadb" % "actadb" % "0.1.0"
```

| Platform | Folder of the native library in the jar |
|---|---|
| Windows | `win32-x86-64` |
| macOS | `darwin-aarch64`, `darwin-x86-64` |
| Linux with glibc 2.34 or later | `linux-aarch64`, `linux-x86-64` |

Java 24 and newer print a warning about native access unless the JVM is started with `--enable-native-access=ALL-UNNAMED`. Java 17 and 21 accept the option too.

## License

ActaDB is available under your choice of the MIT License or Apache License 2.0. The jar includes both license texts and a folder `META-INF/licenses` with the Rust dependencies' license and attribution files. JNA is a dependency of its own, under the Apache License 2.0 or the LGPL 2.1 or later.

## Build and test

You need the Rust toolchain of this repository, a JDK of version 17 or newer and Maven 3.6.3 or newer. Both commands run from the root of the repository. The first one builds the native library, the second one builds the Java library and runs its tests.

```sh
cargo build --release -p actadb-ffi
mvn -f bindings/jvm/pom.xml verify
```

The first run of Maven downloads JNA, JUnit and the Maven plugins.

## Use it

To use a local checkout, install the library into your local Maven repository and add the dependency from above to your project.

```sh
mvn -f bindings/jvm/pom.xml install
```

A library that was built this way holds no native library. Start your application with the folder that holds the native library of your build.

```sh
java -Djna.library.path=path/to/actadb/target/release --enable-native-access=ALL-UNNAMED -jar your-application.jar
```

The function `claimName` stores a name only if no one has claimed it before.

```java
import dev.actadb.Commit;
import dev.actadb.Event;
import dev.actadb.EventStore;
import dev.actadb.Query;
import java.nio.charset.StandardCharsets;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.List;

public final class ClaimName {
    public static void main(String[] args) {
        try (var store = EventStore.open(Path.of("events.redb"))) {
            System.out.println("first call: " + claimName(store, "ada"));
            System.out.println("second call: " + claimName(store, "ada"));
        }
    }

    static String claimName(EventStore store, String name) {
        byte[] wanted = name.getBytes(StandardCharsets.UTF_8);
        var query = Query.eventTypes("NameClaimed");
        for (int attempt = 1; attempt <= 3; attempt++) {
            var selection = store.query(query);
            for (var record : selection.records()) {
                if (Arrays.equals(record.payload(), wanted)) {
                    return "Taken";
                }
            }

            var claimed = new Event("NameClaimed", wanted);
            var commit = store.append(List.of(claimed), selection.token());
            if (commit instanceof Commit.Appended) {
                return "Claimed";
            }
        }

        return "NotProcessed";
    }
}
```

The first run prints `Claimed` and `Taken`. Every later run prints `Taken` twice, because `events.redb` still holds the name.

## The same in Kotlin

```kotlin
import dev.actadb.Commit
import dev.actadb.Event
import dev.actadb.EventStore
import dev.actadb.Query

fun claimName(store: EventStore, name: String): String {
    val query = Query.eventTypes("NameClaimed")
    repeat(3) {
        val selection = store.query(query)
        if (selection.records.any { it.payload.decodeToString() == name }) {
            return "Taken"
        }

        val claimed = Event("NameClaimed", name.encodeToByteArray())
        if (store.append(listOf(claimed), selection.token) is Commit.Appended) {
            return "Claimed"
        }
    }

    return "NotProcessed"
}
```

## The same in Scala

```scala
import dev.actadb.{Commit, Event, EventStore, Query}
import java.util.List as JavaList
import scala.jdk.CollectionConverters.*

def claimName(store: EventStore, name: String, attempt: Int = 1): String =
  val selection = store.query(Query.eventTypes("NameClaimed"))
  val names = selection.records.asScala.map(record => String(record.payload, "UTF-8"))
  if names.contains(name) then "Taken"
  else
    val claimed = Event("NameClaimed", name.getBytes("UTF-8"))
    store.append(JavaList.of(claimed), selection.token) match
      case _: Commit.Appended => "Claimed"
      case _: Commit.Conflict if attempt < 3 => claimName(store, name, attempt + 1)
      case _: Commit.Conflict => "NotProcessed"
```

## Interface

The package is `dev.actadb`. The types and functions are those of the Rust library.

| Rust | Java |
|---|---|
| `EventStore::open(path)` | `EventStore.open(path)` |
| `Query::event_types([...])` | `Query.eventTypes(...)` |
| `store.query(&query)` | `store.query(query)` |
| `store.query_after(&checkpoint)` | `store.queryAfter(checkpoint)` |
| `store.append(events, None)` | `store.append(events)` |
| `store.append(events, Some(token))` | `store.append(events, token)` |
| `Commit::Appended { .. }`, `Commit::Conflict` | `Commit.Appended`, `Commit.Conflict` |
| `EventReader::open(path)` | `EventReader.open(path)` |
| `reader.records_after(position, limit)` | `reader.recordsAfter(position, limit)` |

A few things are specific to the JVM:

- A path is a `java.nio.file.Path`. A position and a recorded time are a `long`.
- An append without a condition takes only the events. An append with a condition takes the events and the token.
- A token serves one append, as in Rust. A second append with the same token throws an `IllegalStateException`.
- A conflict is a value, `Commit.Conflict`, and not an exception. `Commit` is a sealed interface with these 2 cases.
- A query without event types and an append without events throw an `IllegalArgumentException`. A failure of the storage file throws a `StoreException` with the message of the store.
- One `EventStore` can be used from several threads at the same time. An application opens it once and shares it.
- `EventStore` and `EventReader` are closed with `close`, for example by a `try` statement with resources. An application closes its store when it stops. A storage file that was not closed is repaired by the next `EventStore.open`, and until then `EventReader.open` and `actadb-inspect` refuse it.
- The library needs a 64-bit JVM.

## How it is built

`src/main/java/dev/actadb` holds the Java library, one type per file. The 10 public types are the interface. The other types are visible only inside the package: they hold the native calls, the pointers of the native library and the frames. The [`actadb-ffi` README](../../crates/actadb-ffi/README.md) describes the native library and its interface.

`src/test/java/dev/actadb` holds the tests. They open real storage files in the temporary folder of the system.
