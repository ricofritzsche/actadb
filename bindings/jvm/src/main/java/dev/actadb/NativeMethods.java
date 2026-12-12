package dev.actadb;

import com.sun.jna.Native;
import com.sun.jna.Pointer;
import com.sun.jna.ptr.LongByReference;
import com.sun.jna.ptr.PointerByReference;

/**
 * The functions of the native library actadb_ffi, which is built from the crate actadb-ffi.
 * A length is a {@code long}, so the library is loaded only by a 64-bit JVM.
 */
final class NativeMethods {
    private static final String LIBRARY = "actadb_ffi";

    static {
        if (Native.SIZE_T_SIZE != Long.BYTES) {
            throw new UnsatisfiedLinkError("ActaDB needs a 64-bit JVM.");
        }
        try {
            Native.register(NativeMethods.class, LIBRARY);
        } catch (UnsatisfiedLinkError error) {
            var missing = new UnsatisfiedLinkError(
                    "The native library actadb_ffi could not be loaded. The package on Maven Central carries it for"
                            + " Windows x64, macOS on Apple silicon and Intel, and Linux with glibc 2.34 or later on"
                            + " x64 and ARM64. For another platform or a build from source, build it from the root of"
                            + " the repository with `cargo build --release -p actadb-ffi` and start the JVM with"
                            + " -Djna.library.path=<repository>/target/release");
            missing.initCause(error);
            throw missing;
        }
    }

    private NativeMethods() {
    }

    static native int actadb_store_open(byte[] path, long pathLength, PointerByReference store);

    static native void actadb_store_close(Pointer store);

    static native int actadb_store_query(Pointer store, byte[] names, long namesLength, Pointer selection);

    static native int actadb_store_query_after(Pointer store, Pointer checkpoint, Pointer selection);

    static native int actadb_store_append(
            Pointer store, byte[] events, long eventsLength, Pointer token, Pointer commit);

    static native int actadb_reader_open(byte[] path, long pathLength, PointerByReference reader);

    static native int actadb_reader_records_after(
            Pointer reader, long position, long limit, PointerByReference records, LongByReference recordsLength);

    static native void actadb_reader_close(Pointer reader);

    static native void actadb_buffer_free(Pointer pointer, long length);

    static native void actadb_token_free(Pointer token);

    static native void actadb_checkpoint_free(Pointer checkpoint);

    static native long actadb_last_error_message(byte[] buffer, long capacity);
}
