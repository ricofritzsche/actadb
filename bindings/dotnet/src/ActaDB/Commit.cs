namespace ActaDB;

/// <summary>The answer to an append: the positions that were stored, or a conflict that stored nothing.</summary>
public abstract record Commit
{
    private Commit()
    {
    }

    /// <summary>The events were stored at these positions.</summary>
    public sealed record Appended(long FirstPosition, long LastPosition) : Commit;

    /// <summary>An event of the queried types was stored after the read of the token. Nothing was stored.</summary>
    public sealed record Conflict : Commit;
}
