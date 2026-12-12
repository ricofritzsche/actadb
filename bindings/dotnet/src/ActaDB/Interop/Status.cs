using System.Text;

namespace ActaDB.Interop;

/// <summary>The status that every function of the native library returns.</summary>
internal static class Status
{
    private const int Ok = 0;
    private const int EmptyQuery = 3;
    private const int NoEvents = 4;

    /// <summary>Throws for every status except 0. It is called on the thread of the native call.</summary>
    internal static void Check(int status)
    {
        if (status == Ok)
        {
            return;
        }

        throw status switch
        {
            EmptyQuery => new ArgumentException("A query needs at least one event type."),
            NoEvents => new ArgumentException("An append needs at least one event."),
            _ => new StoreException(LastErrorMessage()),
        };
    }

    private static unsafe string LastErrorMessage()
    {
        var length = NativeMethods.actadb_last_error_message(null, 0);
        var buffer = new byte[checked((int)length)];
        fixed (byte* pointer = buffer)
        {
            NativeMethods.actadb_last_error_message(pointer, (nuint)buffer.Length);
        }

        return Encoding.UTF8.GetString(buffer);
    }
}
