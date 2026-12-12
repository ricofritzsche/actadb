namespace ActaDB;

/// <summary>
/// An event kept by the store. The store sets the position and the recorded time
/// (milliseconds since the Unix epoch in UTC).
/// </summary>
public sealed record EventRecord(long Position, long RecordedAt, string EventType, byte[] Payload);
