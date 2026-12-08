using System.Runtime.InteropServices;

namespace ActaDB.Interop;

/// <summary>The native reader. It is closed when no call uses it any more.</summary>
internal sealed class ReaderHandle : SafeHandle
{
    public ReaderHandle()
        : base(0, ownsHandle: true)
    {
    }

    public override bool IsInvalid => handle == 0;

    protected override bool ReleaseHandle()
    {
        NativeMethods.actadb_reader_close(handle);
        return true;
    }
}
