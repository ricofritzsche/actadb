package dev.actadb;

import com.sun.jna.Pointer;
import java.io.ByteArrayOutputStream;
import java.nio.BufferUnderflowException;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.CharBuffer;
import java.nio.charset.CharacterCodingException;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.Objects;

/**
 * The frames that cross the border to the native library. A field is its length as 4 bytes,
 * little-endian, followed by that many bytes.
 */
final class Frames {
    private static final String CANNOT_BE_READ = "The native library returned a records frame that cannot be read.";

    private Frames() {
    }

    /** A text as UTF-8 bytes, without a length. A text that is not valid Unicode is refused. */
    static byte[] text(String text) {
        try {
            ByteBuffer bytes = StandardCharsets.UTF_8.newEncoder()
                    .onMalformedInput(CodingErrorAction.REPORT)
                    .onUnmappableCharacter(CodingErrorAction.REPORT)
                    .encode(CharBuffer.wrap(text));
            byte[] encoded = new byte[bytes.remaining()];
            bytes.get(encoded);
            return encoded;
        } catch (CharacterCodingException malformed) {
            throw new IllegalArgumentException(
                    "A text is not valid Unicode and cannot be written as UTF-8.", malformed);
        }
    }

    /** The names of a query: one text field per name. */
    static byte[] names(List<String> names) {
        var frame = new ByteArrayOutputStream();
        for (String name : names) {
            writeField(frame, text(name));
        }
        return frame.toByteArray();
    }

    /** The events of an append: per event a text field with its type and a field with its payload. */
    static byte[] events(List<Event> events) {
        var frame = new ByteArrayOutputStream();
        for (Event event : events) {
            writeField(frame, text(Objects.requireNonNull(event.eventType(), "eventType")));
            writeField(frame, Objects.requireNonNull(event.payload(), "payload"));
        }
        return frame.toByteArray();
    }

    /**
     * The records of a records frame: per record its position as 8 bytes, its recorded time as 8 bytes,
     * a field with its type and a field with its payload.
     */
    static List<EventRecord> records(Pointer frame, long length) {
        return records(frame, length, Integer.MAX_VALUE);
    }

    /**
     * Reads the frame in windows of at most {@code window} bytes, because a buffer of the JVM holds
     * less than 2 GB and a frame can be larger. A record that a window cuts off starts the next window.
     */
    static List<EventRecord> records(Pointer frame, long length, int window) {
        var records = new ArrayList<EventRecord>();
        long offset = 0;
        while (offset < length) {
            ByteBuffer view = frame.getByteBuffer(offset, Math.min(length - offset, window))
                    .order(ByteOrder.LITTLE_ENDIAN);
            int taken = takeRecords(view, records);
            if (taken == 0) {
                throw new StoreException(CANNOT_BE_READ);
            }
            offset += taken;
        }
        return records;
    }

    /** Adds every record that the view holds as a whole and returns the number of bytes they take. */
    private static int takeRecords(ByteBuffer view, List<EventRecord> records) {
        int taken = 0;
        try {
            while (view.hasRemaining()) {
                long position = view.getLong();
                long recordedAt = view.getLong();
                String eventType = new String(takeField(view), StandardCharsets.UTF_8);
                byte[] payload = takeField(view);
                records.add(new EventRecord(position, recordedAt, eventType, payload));
                taken = view.position();
            }
        } catch (BufferUnderflowException cutOff) {
            // The view ends inside a record. The caller starts the next view at this record.
        }
        return taken;
    }

    private static byte[] takeField(ByteBuffer view) {
        int length = view.getInt();
        if (length < 0) {
            throw new StoreException(CANNOT_BE_READ);
        }
        if (length > view.remaining()) {
            throw new BufferUnderflowException();
        }
        byte[] field = new byte[length];
        view.get(field);
        return field;
    }

    private static void writeField(ByteArrayOutputStream frame, byte[] bytes) {
        frame.writeBytes(ByteBuffer.allocate(4).order(ByteOrder.LITTLE_ENDIAN).putInt(bytes.length).array());
        frame.writeBytes(bytes);
    }
}
