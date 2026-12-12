package dev.actadb;

import com.sun.jna.Pointer;
import java.util.Collections;
import java.util.List;

/** A records frame in a buffer of the native library. */
final class RecordsBuffer {
    private RecordsBuffer() {
    }

    /** Reads the records and frees the buffer, also when the frame cannot be read. */
    static List<EventRecord> take(Pointer records, long length) {
        try {
            return Collections.unmodifiableList(Frames.records(records, length));
        } finally {
            NativeMethods.actadb_buffer_free(records, length);
        }
    }
}
