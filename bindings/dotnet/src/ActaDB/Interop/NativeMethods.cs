using System.Runtime.InteropServices;

namespace ActaDB.Interop;

/// <summary>The functions of the native library actadb_ffi, which is built from the crate actadb-ffi.</summary>
internal static unsafe partial class NativeMethods
{
    private const string Library = "actadb_ffi";

    [LibraryImport(Library)]
    internal static partial int actadb_store_open(byte* path, nuint pathLength, out StoreHandle store);

    [LibraryImport(Library)]
    internal static partial void actadb_store_close(nint store);

    [LibraryImport(Library)]
    internal static partial int actadb_store_query(
        StoreHandle store, byte* names, nuint namesLength, out RawSelection selection);

    [LibraryImport(Library)]
    internal static partial int actadb_store_query_after(
        StoreHandle store, CheckpointHandle checkpoint, out RawSelection selection);

    [LibraryImport(Library)]
    internal static partial int actadb_store_append(
        StoreHandle store, byte* events, nuint eventsLength, nint token, out RawCommit commit);

    [LibraryImport(Library)]
    internal static partial int actadb_reader_open(byte* path, nuint pathLength, out ReaderHandle reader);

    [LibraryImport(Library)]
    internal static partial int actadb_reader_records_after(
        ReaderHandle reader, ulong position, ulong limit, out nint records, out nuint recordsLength);

    [LibraryImport(Library)]
    internal static partial void actadb_reader_close(nint reader);

    [LibraryImport(Library)]
    internal static partial void actadb_buffer_free(nint pointer, nuint length);

    [LibraryImport(Library)]
    internal static partial void actadb_token_free(nint token);

    [LibraryImport(Library)]
    internal static partial void actadb_checkpoint_free(nint checkpoint);

    [LibraryImport(Library)]
    internal static partial nuint actadb_last_error_message(byte* buffer, nuint capacity);
}
