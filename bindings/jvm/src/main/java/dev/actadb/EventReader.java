package dev.actadb;

import com.sun.jna.Pointer;
import com.sun.jna.ptr.LongByReference;
import com.sun.jna.ptr.PointerByReference;
import java.nio.file.Path;
import java.util.List;

/**
 * A read-only view of every record of an existing storage file, without a filter by event type.
 * It also opens a file that a process has open as a store.
 */
public final class EventReader implements AutoCloseable {
    private final NativePointer reader;

    private EventReader(Pointer reader) {
        this.reader = new NativePointer(reader, NativeMethods::actadb_reader_close, "The reader is closed.");
    }

    /** Opens an existing storage file read-only. It does not create a file. */
    public static EventReader open(Path path) {
        byte[] text = Frames.text(path.toString());
        var reader = new PointerByReference();
        Status.check(NativeMethods.actadb_reader_open(text, text.length, reader));
        return new EventReader(reader.getValue());
    }

    /** Reads at most {@code limit} records after the position, in the order of their positions. */
    public List<EventRecord> recordsAfter(long position, int limit) {
        if (position < 0) {
            throw new IllegalArgumentException("A position is not negative.");
        }
        if (limit < 0) {
            throw new IllegalArgumentException("A limit is not negative.");
        }
        return reader.use(pointer -> {
            var records = new PointerByReference();
            var length = new LongByReference();
            Status.check(NativeMethods.actadb_reader_records_after(pointer, position, limit, records, length));
            return RecordsBuffer.take(records.getValue(), length.getValue());
        });
    }

    /** Closes the storage file, after the calls that still run. A second call does nothing. */
    @Override
    public void close() {
        reader.giveBack();
    }
}
