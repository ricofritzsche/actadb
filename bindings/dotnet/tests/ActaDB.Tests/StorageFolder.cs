namespace ActaDB.Tests;

/// A folder of its own for the storage file of one test. It is removed at the end of the test.
public sealed class StorageFolder : IDisposable
{
    private readonly string folder = Directory.CreateTempSubdirectory("actadb-tests-").FullName;

    public string File => Path.Combine(folder, "events.redb");

    public void Dispose() => Directory.Delete(folder, recursive: true);
}
