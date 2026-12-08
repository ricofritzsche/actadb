using System.Text;

namespace ActaDB.Tests;

/// Writes records as one line of text, so that a test compares them with a hand-written line.
public static class Described
{
    /// Position, event type and payload of every record, such as "1 A one | 3 C three".
    public static string Records(IEnumerable<EventRecord> records) =>
        string.Join(" | ", records.Select(record =>
            $"{record.Position} {record.EventType} {Encoding.UTF8.GetString(record.Payload)}"));

    public static Event Event(string eventType, string payload) =>
        new(eventType, Encoding.UTF8.GetBytes(payload));
}
