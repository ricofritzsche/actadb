using Xunit;

namespace ActaDB.Tests;

public class EventStoreFailureTests
{
    [Fact]
    public void A_query_without_event_types_throws_an_argument_exception()
    {
        using var folder = new StorageFolder();
        using var store = EventStore.Open(folder.File);

        var exception = Assert.Throws<ArgumentException>(() => store.Query(Query.EventTypes()));

        Assert.Equal("A query needs at least one event type.", exception.Message);
    }

    [Fact]
    public void An_append_without_events_throws_an_argument_exception()
    {
        using var folder = new StorageFolder();
        using var store = EventStore.Open(folder.File);

        var exception = Assert.Throws<ArgumentException>(() => store.Append([], token: null));

        Assert.Equal("An append needs at least one event.", exception.Message);
    }

    [Fact]
    public void A_token_serves_one_append_and_a_second_use_throws()
    {
        using var folder = new StorageFolder();
        using var store = EventStore.Open(folder.File);
        var selection = store.Query(Query.EventTypes("A"));
        store.Append([Described.Event("A", "one")], selection.Token);

        var exception = Assert.Throws<InvalidOperationException>(
            () => store.Append([Described.Event("A", "two")], selection.Token));

        Assert.Equal("A token serves one append, and this token was already used.", exception.Message);
        Assert.Equal("1 A one", Described.Records(store.Query(Query.EventTypes("A")).Records));
    }

    [Fact]
    public void A_storage_file_in_a_missing_folder_throws_a_store_exception()
    {
        using var folder = new StorageFolder();
        var path = Path.Combine(Path.GetDirectoryName(folder.File)!, "missing", "events.redb");

        var exception = Assert.Throws<StoreException>(() => EventStore.Open(path));

        Assert.StartsWith("record storage failed: ", exception.Message);
    }

    [Fact]
    public void A_closed_store_throws_an_object_disposed_exception()
    {
        using var folder = new StorageFolder();
        var store = EventStore.Open(folder.File);
        var selection = store.Query(Query.EventTypes("A"));
        store.Dispose();

        Assert.Throws<ObjectDisposedException>(() => store.Query(Query.EventTypes("A")));
        Assert.Throws<ObjectDisposedException>(() => store.QueryAfter(selection.Checkpoint));
        Assert.Throws<ObjectDisposedException>(() => store.Append([Described.Event("A", "one")], selection.Token));
    }
}
