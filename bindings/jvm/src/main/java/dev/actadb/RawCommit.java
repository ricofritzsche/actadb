package dev.actadb;

import com.sun.jna.Memory;
import com.sun.jna.Pointer;

/**
 * The answer to an append as the native library writes it: the kind as 4 bytes, then the first and the
 * last position as 8 bytes each. On a 64-bit platform the positions start at the bytes 8 and 16.
 */
final class RawCommit {
    private static final int KIND = 0;
    private static final int FIRST_POSITION = 8;
    private static final int LAST_POSITION = 16;
    private static final int SIZE = 24;

    private static final int APPENDED = 0;
    private static final int CONFLICT = 1;

    private final Memory place = new Memory(SIZE);

    /** The place that the native library writes to. */
    Pointer place() {
        return place;
    }

    Commit toCommit() {
        int kind = place.getInt(KIND);
        return switch (kind) {
            case APPENDED -> new Commit.Appended(place.getLong(FIRST_POSITION), place.getLong(LAST_POSITION));
            case CONFLICT -> new Commit.Conflict();
            default -> throw new StoreException(
                    "The native library answered an append with the unknown kind " + kind + ".");
        };
    }
}
