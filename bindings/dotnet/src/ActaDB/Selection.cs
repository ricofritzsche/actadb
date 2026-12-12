namespace ActaDB;

/// <summary>
/// The matching records in the order of their positions, with the token and the checkpoint of the same read.
/// </summary>
public sealed record Selection(IReadOnlyList<EventRecord> Records, ContextToken Token, Checkpoint Checkpoint);
