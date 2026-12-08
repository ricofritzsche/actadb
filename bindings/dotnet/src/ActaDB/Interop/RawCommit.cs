using System.Runtime.InteropServices;

namespace ActaDB.Interop;

/// <summary>The answer to an append as the native library writes it.</summary>
[StructLayout(LayoutKind.Sequential)]
internal struct RawCommit
{
    private const int Appended = 0;
    private const int Conflict = 1;

    public int Kind;
    public ulong FirstPosition;
    public ulong LastPosition;

    internal readonly Commit ToCommit() => Kind switch
    {
        Appended => new Commit.Appended(checked((long)FirstPosition), checked((long)LastPosition)),
        Conflict => new Commit.Conflict(),
        _ => throw new StoreException($"The native library answered an append with the unknown kind {Kind}."),
    };
}
