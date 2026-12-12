using System.Runtime.InteropServices;

namespace ActaDB.Interop;

/// <summary>A native checkpoint. It is freed when the checkpoint is no longer referenced.</summary>
internal sealed class CheckpointHandle : SafeHandle
{
    public CheckpointHandle(nint checkpoint)
        : base(0, ownsHandle: true) => SetHandle(checkpoint);

    public override bool IsInvalid => handle == 0;

    protected override bool ReleaseHandle()
    {
        NativeMethods.actadb_checkpoint_free(handle);
        return true;
    }
}
