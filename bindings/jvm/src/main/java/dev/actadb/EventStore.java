package dev.actadb;

import com.sun.jna.Pointer;
import com.sun.jna.ptr.PointerByReference;
import java.nio.file.Path;
import java.util.List;
import java.util.Objects;

/**
 * An event store in one storage file, with two functions: query and append. queryAfter is a query
 * that continues after the checkpoint of an earlier read. One store can be used from several threads.
 */
public final class EventStore implements AutoCloseable {
    private final NativePointer store;

    private EventStore(Pointer store) {
        this.store = new NativePointer(store, NativeMethods::actadb_store_close, "The store is closed.");
    }

    /**
     * Opens or creates the storage file. Other processes can open the same file at the same time,
     * as a store or as a reader.
     */
    public static EventStore open(Path path) {
        byte[] text = Frames.text(path.toString());
        var store = new PointerByReference();
        Status.check(NativeMethods.actadb_store_open(text, text.length, store));
        return new EventStore(store.getValue());
    }

    /** Reads all events of the event types of the query, in the order of their positions. */
    public Selection query(Query query) {
        byte[] names = Frames.names(query.names());
        return store.use(pointer -> {
            var raw = new RawSelection();
            Status.check(NativeMethods.actadb_store_query(pointer, names, names.length, raw.place()));
            return raw.toSelection();
        });
    }

    /** Reads the events that were stored after the checkpoint, for the event types of its read. */
    public Selection queryAfter(Checkpoint checkpoint) {
        Objects.requireNonNull(checkpoint, "checkpoint");
        return store.use(pointer -> checkpoint.use(point -> {
            var raw = new RawSelection();
            Status.check(NativeMethods.actadb_store_query_after(pointer, point, raw.place()));
            return raw.toSelection();
        }));
    }

    /** Stores the events without a condition. */
    public Commit append(List<Event> events) {
        return store(events, null);
    }

    /**
     * Stores the events with a token as the condition. The store refuses the append when an event of
     * the queried types was stored after the read of the token, and answers with a conflict.
     */
    public Commit append(List<Event> events, ContextToken token) {
        return store(events, Objects.requireNonNull(token, "token"));
    }

    private Commit store(List<Event> events, ContextToken token) {
        byte[] frame = Frames.events(events);
        return store.use(pointer -> {
            var raw = new RawCommit();
            // The token is taken here, after the check that the store is open: the native call consumes it.
            Pointer taken = token == null ? null : token.take();
            Status.check(NativeMethods.actadb_store_append(pointer, frame, frame.length, taken, raw.place()));
            return raw.toCommit();
        });
    }

    /** Closes the storage file, after the calls that still run. A second call does nothing. */
    @Override
    public void close() {
        store.giveBack();
    }
}
