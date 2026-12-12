package dev.actadb;

import com.sun.jna.Pointer;
import java.util.function.Function;

/**
 * The point of one read. The caller keeps it and hands it to queryAfter to read only the later records.
 * It can be used for more than one read.
 */
public final class Checkpoint {
    private final NativePointer checkpoint;

    Checkpoint(Pointer checkpoint) {
        this.checkpoint = new NativePointer(
                checkpoint, NativeMethods::actadb_checkpoint_free, "The checkpoint was freed.");
    }

    /** Runs a read with the native checkpoint, which stays valid until the read is done. */
    <T> T use(Function<Pointer, T> read) {
        return checkpoint.use(read);
    }
}
