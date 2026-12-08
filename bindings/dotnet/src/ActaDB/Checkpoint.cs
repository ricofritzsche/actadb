using ActaDB.Interop;

namespace ActaDB;

/// <summary>
/// The point of one read. The caller keeps it and hands it to QueryAfter to read only the later records.
/// It can be used for more than one read.
/// </summary>
public sealed class Checkpoint
{
    internal Checkpoint(nint checkpoint) => Handle = new CheckpointHandle(checkpoint);

    internal CheckpointHandle Handle { get; }
}
