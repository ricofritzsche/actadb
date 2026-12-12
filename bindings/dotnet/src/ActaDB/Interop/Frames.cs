using System.Buffers.Binary;
using System.Text;

namespace ActaDB.Interop;

/// <summary>
/// The frames that cross the border to the native library. A field is its length as 4 bytes,
/// little-endian, followed by that many bytes.
/// </summary>
internal static class Frames
{
    private static readonly UTF8Encoding Utf8 = new(encoderShouldEmitUTF8Identifier: false, throwOnInvalidBytes: true);

    /// <summary>A text as UTF-8 bytes, without a length.</summary>
    internal static byte[] Text(string text) => Utf8.GetBytes(text);

    /// <summary>The names of a query: one text field per name.</summary>
    internal static byte[] Names(IReadOnlyList<string> names)
    {
        var frame = new MemoryStream();
        foreach (var name in names)
        {
            ArgumentNullException.ThrowIfNull(name);
            WriteField(frame, Utf8.GetBytes(name));
        }

        return frame.ToArray();
    }

    /// <summary>The events of an append: per event a text field with its type and a field with its payload.</summary>
    internal static byte[] Events(IReadOnlyList<Event> events)
    {
        var frame = new MemoryStream();
        foreach (var appended in events)
        {
            ArgumentNullException.ThrowIfNull(appended);
            ArgumentNullException.ThrowIfNull(appended.EventType);
            ArgumentNullException.ThrowIfNull(appended.Payload);
            WriteField(frame, Utf8.GetBytes(appended.EventType));
            WriteField(frame, appended.Payload);
        }

        return frame.ToArray();
    }

    /// <summary>
    /// The records of a records frame: per record its position as 8 bytes, its recorded time as 8 bytes,
    /// a field with its type and a field with its payload.
    /// </summary>
    internal static unsafe List<EventRecord> Records(byte* frame, nuint length)
    {
        var records = new List<EventRecord>();
        var end = frame + length;
        while (frame < end)
        {
            var position = BinaryPrimitives.ReadUInt64LittleEndian(Take(ref frame, end, 8));
            var recordedAt = BinaryPrimitives.ReadInt64LittleEndian(Take(ref frame, end, 8));
            var eventType = Utf8.GetString(TakeField(ref frame, end));
            var payload = TakeField(ref frame, end).ToArray();
            records.Add(new EventRecord(checked((long)position), recordedAt, eventType, payload));
        }

        return records;
    }

    private static void WriteField(MemoryStream frame, ReadOnlySpan<byte> bytes)
    {
        Span<byte> length = stackalloc byte[4];
        BinaryPrimitives.WriteUInt32LittleEndian(length, (uint)bytes.Length);
        frame.Write(length);
        frame.Write(bytes);
    }

    private static unsafe ReadOnlySpan<byte> TakeField(ref byte* frame, byte* end)
    {
        var length = BinaryPrimitives.ReadUInt32LittleEndian(Take(ref frame, end, 4));
        return Take(ref frame, end, length);
    }

    private static unsafe ReadOnlySpan<byte> Take(ref byte* frame, byte* end, uint count)
    {
        if ((nuint)(end - frame) < count || count > int.MaxValue)
        {
            throw new StoreException("The native library returned a records frame that cannot be read.");
        }

        var taken = new ReadOnlySpan<byte>(frame, (int)count);
        frame += count;
        return taken;
    }
}
