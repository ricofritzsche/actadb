using System.Runtime.InteropServices;

namespace ActaDB.Interop;

/// <summary>
/// A native token. An append takes it and consumes it. A token that no append took is freed
/// when it is no longer referenced.
/// </summary>
internal sealed class TokenHandle : SafeHandle
{
    public TokenHandle(nint token)
        : base(0, ownsHandle: true) => SetHandle(token);

    public override bool IsInvalid => handle == 0;

    /// <summary>Hands out the native token once. Every later call returns 0.</summary>
    internal nint Take() => Interlocked.Exchange(ref handle, 0);

    protected override bool ReleaseHandle()
    {
        NativeMethods.actadb_token_free(handle);
        return true;
    }
}
