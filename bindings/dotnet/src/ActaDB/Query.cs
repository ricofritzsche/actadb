namespace ActaDB;

/// <summary>The event types to read. The store does not look into a payload.</summary>
public sealed class Query
{
    private Query(IReadOnlyList<string> names) => Names = names;

    internal IReadOnlyList<string> Names { get; }

    /// <summary>Names the event types of a query. It does not read the store.</summary>
    public static Query EventTypes(params string[] names)
    {
        ArgumentNullException.ThrowIfNull(names);
        return new Query(names.Distinct().OrderBy(name => name, StringComparer.Ordinal).ToArray());
    }
}
