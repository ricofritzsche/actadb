package dev.actadb;

import com.sun.jna.Pointer;

/**
 * What one read saw: its event types and the point up to which the store was read. It is handed to
 * one append as its condition. It cannot be created or opened outside the store, and it serves one append.
 */
public final class ContextToken {
    private static final String USED = "A token serves one append, and this token was already used.";

    private final NativePointer token;

    ContextToken(Pointer token) {
        this.token = new NativePointer(token, NativeMethods::actadb_token_free, USED);
    }

    /** Gives the token away for one append. A second call throws. */
    Pointer take() {
        Pointer taken = token.take();
        if (taken == null) {
            throw new IllegalStateException(USED);
        }
        return taken;
    }
}
