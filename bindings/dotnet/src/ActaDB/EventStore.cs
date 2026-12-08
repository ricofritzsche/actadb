using ActaDB.Interop;

namespace ActaDB;

/// <summary>
/// An event store in one storage file, with two functions: query and append. QueryAfter is a query
/// that continues after the checkpoint of an earlier read. One store can be used from several threads.
/// </summary>
public sealed class EventStore : IDisposable
{
    private readonly StoreHandle handle;

    private EventStore(StoreHandle handle) => this.handle = handle;

    /// <summary>
    /// Opens or creates the storage file. Other processes can open the same file at the same time,
    /// as a store or as a reader.
    /// </summary>
    public static unsafe EventStore Open(string path)
    {
        ArgumentException.ThrowIfNullOrEmpty(path);
        var text = Frames.Text(path);
        StoreHandle handle;
        fixed (byte* pointer = text)
        {
            Status.Check(NativeMethods.actadb_store_open(pointer, (nuint)text.Length, out handle));
        }

        return new EventStore(handle);
    }

    /// <summary>Reads all events of the event types of the query, in the order of their positions.</summary>
    public unsafe Selection Query(Query query)
    {
        ArgumentNullException.ThrowIfNull(query);
        var names = Frames.Names(query.Names);
        RawSelection raw;
        fixed (byte* pointer = names)
        {
            Status.Check(NativeMethods.actadb_store_query(handle, pointer, (nuint)names.Length, out raw));
        }

        return raw.ToSelection();
    }

    /// <summary>Reads the events that were stored after the checkpoint, for the event types of its read.</summary>
    public Selection QueryAfter(Checkpoint checkpoint)
    {
        ArgumentNullException.ThrowIfNull(checkpoint);
        Status.Check(NativeMethods.actadb_store_query_after(handle, checkpoint.Handle, out var raw));
        return raw.ToSelection();
    }

    /// <summary>
    /// Stores the events. With a token, the store refuses the append when an event of the queried
    /// types was stored after the read of the token, and answers with a conflict. Without a token
    /// the append has no condition.
    /// </summary>
    public unsafe Commit Append(IReadOnlyList<Event> events, ContextToken? token)
    {
        ArgumentNullException.ThrowIfNull(events);
        var frame = Frames.Events(events);
        var taken = token?.Take() ?? 0;
        RawCommit raw;
        try
        {
            fixed (byte* pointer = frame)
            {
                Status.Check(NativeMethods.actadb_store_append(handle, pointer, (nuint)frame.Length, taken, out raw));
            }
        }
        catch (ObjectDisposedException)
        {
            // The call did not reach the native library, so the token was not consumed there.
            NativeMethods.actadb_token_free(taken);
            throw;
        }

        return raw.ToCommit();
    }

    /// <summary>Closes the storage file. Tokens and checkpoints of this store must not be used afterwards.</summary>
    public void Dispose() => handle.Dispose();
}
