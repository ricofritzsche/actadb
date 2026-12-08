using ActaDB.Interop;

namespace ActaDB;

/// <summary>
/// What one read saw: its event types and the point up to which the store was read. It is handed to
/// one append as its condition. It cannot be created or opened outside the store, and it serves one append.
/// </summary>
public sealed class ContextToken
{
    private readonly TokenHandle handle;

    internal ContextToken(nint token) => handle = new TokenHandle(token);

    /// <summary>Gives the token away for one append. A second call throws.</summary>
    internal nint Take()
    {
        var token = handle.Take();
        if (token == 0)
        {
            throw new InvalidOperationException("A token serves one append, and this token was already used.");
        }

        return token;
    }
}
