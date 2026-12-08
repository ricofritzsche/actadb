namespace ActaDB;

/// <summary>An event handed to the store: a type name and payload bytes. The store never opens the payload.</summary>
public sealed record Event(string EventType, byte[] Payload);
