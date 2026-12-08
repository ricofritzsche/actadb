using ActaDB.Interop;

namespace ActaDB;

/// <summary>
/// A read-only view of every record of an existing storage file, without a filter by event type.
/// It also opens a file that a process has open as a store.
/// </summary>
public sealed class EventReader : IDisposable
{
    private readonly ReaderHandle handle;

    private EventReader(ReaderHandle handle) => this.handle = handle;

    /// <summary>Opens an existing storage file read-only. It does not create a file.</summary>
    public static unsafe EventReader Open(string path)
    {
        ArgumentException.ThrowIfNullOrEmpty(path);
        var text = Frames.Text(path);
        ReaderHandle handle;
        fixed (byte* pointer = text)
        {
            Status.Check(NativeMethods.actadb_reader_open(pointer, (nuint)text.Length, out handle));
        }

        return new EventReader(handle);
    }

    /// <summary>Reads at most <paramref name="limit"/> records after the position, in the order of their positions.</summary>
    public IReadOnlyList<EventRecord> RecordsAfter(long position, int limit)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(position);
        ArgumentOutOfRangeException.ThrowIfNegative(limit);
        Status.Check(NativeMethods.actadb_reader_records_after(
            handle, (ulong)position, (ulong)limit, out var records, out var length));
        return RecordsBuffer.Take(records, length);
    }

    /// <summary>Closes the storage file.</summary>
    public void Dispose() => handle.Dispose();
}
