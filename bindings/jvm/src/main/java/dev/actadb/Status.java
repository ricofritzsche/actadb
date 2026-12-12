package dev.actadb;

import java.nio.charset.StandardCharsets;

/** The status that every function of the native library returns. */
final class Status {
    private static final int OK = 0;
    private static final int EMPTY_QUERY = 3;
    private static final int NO_EVENTS = 4;

    private Status() {
    }

    /** Throws for every status except 0. It is called on the thread of the native call, right after it. */
    static void check(int status) {
        switch (status) {
            case OK -> {
            }
            case EMPTY_QUERY -> throw new IllegalArgumentException("A query needs at least one event type.");
            case NO_EVENTS -> throw new IllegalArgumentException("An append needs at least one event.");
            default -> throw new StoreException(lastErrorMessage());
        }
    }

    private static String lastErrorMessage() {
        long length = NativeMethods.actadb_last_error_message(null, 0);
        byte[] buffer = new byte[Math.toIntExact(length)];
        NativeMethods.actadb_last_error_message(buffer, buffer.length);
        return new String(buffer, StandardCharsets.UTF_8);
    }
}
