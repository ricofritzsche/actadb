package dev.actadb;

import com.sun.jna.Memory;
import com.sun.jna.Pointer;

/**
 * The result of a query as the native library writes it: the pointer to a records frame, the length of
 * the frame, a token and a checkpoint. On a 64-bit platform each of the 4 takes 8 bytes.
 */
final class RawSelection {
    private static final int RECORDS = 0;
    private static final int RECORDS_LENGTH = 8;
    private static final int TOKEN = 16;
    private static final int CHECKPOINT = 24;
    private static final int SIZE = 32;

    private final Memory place = new Memory(SIZE);

    /** The place that the native library writes to. */
    Pointer place() {
        return place;
    }

    /** Takes over the token and the checkpoint, reads the records and frees their buffer. */
    Selection toSelection() {
        var token = new ContextToken(place.getPointer(TOKEN));
        var checkpoint = new Checkpoint(place.getPointer(CHECKPOINT));
        var records = RecordsBuffer.take(place.getPointer(RECORDS), place.getLong(RECORDS_LENGTH));
        return new Selection(records, token, checkpoint);
    }
}
