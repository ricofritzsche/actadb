namespace ActaDB.Interop;

/// <summary>A records frame in a buffer of the native library.</summary>
internal static class RecordsBuffer
{
    /// <summary>Reads the records and frees the buffer, also when the frame cannot be read.</summary>
    internal static unsafe IReadOnlyList<EventRecord> Take(nint records, nuint length)
    {
        try
        {
            return Frames.Records((byte*)records, length);
        }
        finally
        {
            NativeMethods.actadb_buffer_free(records, length);
        }
    }
}
