using System.Runtime.InteropServices;

namespace ActaDB.Interop;

/// <summary>The result of a query as the native library writes it.</summary>
[StructLayout(LayoutKind.Sequential)]
internal struct RawSelection
{
    public nint Records;
    public nuint RecordsLength;
    public nint Token;
    public nint Checkpoint;

    /// <summary>Takes over the token and the checkpoint, reads the records and frees their buffer.</summary>
    internal readonly Selection ToSelection()
    {
        var token = new ContextToken(Token);
        var checkpoint = new Checkpoint(Checkpoint);
        return new Selection(RecordsBuffer.Take(Records, RecordsLength), token, checkpoint);
    }
}
