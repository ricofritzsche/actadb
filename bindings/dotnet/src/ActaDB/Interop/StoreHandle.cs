using System.Runtime.InteropServices;

namespace ActaDB.Interop;

/// <summary>The native store. It is closed when no call uses it any more.</summary>
internal sealed class StoreHandle : SafeHandle
{
    public StoreHandle()
        : base(0, ownsHandle: true)
    {
    }

    public override bool IsInvalid => handle == 0;

    protected override bool ReleaseHandle()
    {
        NativeMethods.actadb_store_close(handle);
        return true;
    }
}
