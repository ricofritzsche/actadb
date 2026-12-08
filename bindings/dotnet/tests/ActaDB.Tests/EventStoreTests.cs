using Xunit;

namespace ActaDB.Tests;

public class EventStoreTests
{
    [Fact]
    public void An_append_returns_the_positions_of_its_events()
    {
        using var folder = new StorageFolder();
        using var store = EventStore.Open(folder.File);

        var first = store.Append([Described.Event("A", "one"), Described.Event("B", "two")], token: null);
        var second = store.Append([Described.Event("A", "three")], token: null);

        Assert.Equal(new Commit.Appended(1, 2), first);
        Assert.Equal(new Commit.Appended(3, 3), second);
    }

    [Fact]
    public void A_query_returns_the_events_of_its_types_in_the_order_of_their_positions()
    {
        using var folder = new StorageFolder();
        using var store = EventStore.Open(folder.File);
        store.Append([Described.Event("A", "one"), Described.Event("B", "two"), Described.Event("C", "three")], token: null);

        var selection = store.Query(Query.EventTypes("C", "A"));

        Assert.Equal("1 A one | 3 C three", Described.Records(selection.Records));
    }

    [Fact]
    public void An_append_with_a_token_is_refused_when_a_queried_event_was_stored_in_between()
    {
        using var folder = new StorageFolder();
        using var store = EventStore.Open(folder.File);
        var selection = store.Query(Query.EventTypes("A"));
        store.Append([Described.Event("A", "one")], token: null);

        var commit = store.Append([Described.Event("A", "two")], selection.Token);

        Assert.Equal(new Commit.Conflict(), commit);
        Assert.Equal("1 A one", Described.Records(store.Query(Query.EventTypes("A")).Records));
    }

    [Fact]
    public void An_append_with_a_token_is_stored_when_only_other_event_types_were_stored_in_between()
    {
        using var folder = new StorageFolder();
        using var store = EventStore.Open(folder.File);
        var selection = store.Query(Query.EventTypes("A"));
        store.Append([Described.Event("B", "one")], token: null);

        var commit = store.Append([Described.Event("A", "two")], selection.Token);

        Assert.Equal(new Commit.Appended(2, 2), commit);
    }

    [Fact]
    public void A_query_after_a_checkpoint_returns_only_the_new_events_of_its_types()
    {
        using var folder = new StorageFolder();
        using var store = EventStore.Open(folder.File);
        store.Append([Described.Event("A", "one")], token: null);
        var first = store.Query(Query.EventTypes("A"));
        store.Append([Described.Event("B", "two"), Described.Event("A", "three")], token: null);

        var second = store.QueryAfter(first.Checkpoint);

        Assert.Equal("3 A three", Described.Records(second.Records));
    }

    [Fact]
    public void A_checkpoint_can_be_used_for_more_than_one_read()
    {
        using var folder = new StorageFolder();
        using var store = EventStore.Open(folder.File);
        var first = store.Query(Query.EventTypes("A"));
        store.Append([Described.Event("A", "one")], token: null);

        var second = store.QueryAfter(first.Checkpoint);
        var third = store.QueryAfter(first.Checkpoint);

        Assert.Equal("1 A one", Described.Records(second.Records));
        Assert.Equal("1 A one", Described.Records(third.Records));
    }

    [Fact]
    public void The_token_of_a_query_after_a_checkpoint_is_refused_like_the_token_of_a_query()
    {
        using var folder = new StorageFolder();
        using var store = EventStore.Open(folder.File);
        var first = store.Query(Query.EventTypes("A"));
        var second = store.QueryAfter(first.Checkpoint);
        store.Append([Described.Event("A", "one")], token: null);

        var commit = store.Append([Described.Event("A", "two")], second.Token);

        Assert.Equal(new Commit.Conflict(), commit);
    }

    [Fact]
    public void A_payload_comes_back_with_the_same_bytes()
    {
        using var folder = new StorageFolder();
        using var store = EventStore.Open(folder.File);
        store.Append([new Event("Bytes", [0, 255, 10, 0]), new Event("Bytes", [])], token: null);

        var records = store.Query(Query.EventTypes("Bytes")).Records;

        Assert.Equal("00FF0A00", Convert.ToHexString(records[0].Payload));
        Assert.Equal("", Convert.ToHexString(records[1].Payload));
    }

    [Fact]
    public void An_event_type_with_characters_outside_ascii_comes_back_unchanged()
    {
        using var folder = new StorageFolder();
        using var store = EventStore.Open(folder.File);
        store.Append([Described.Event("Größe geändert", "one")], token: null);

        var records = store.Query(Query.EventTypes("Größe geändert")).Records;

        Assert.Equal("1 Größe geändert one", Described.Records(records));
    }

    [Fact]
    public void The_store_sets_the_recorded_time_of_an_event()
    {
        using var folder = new StorageFolder();
        using var store = EventStore.Open(folder.File);
        var before = DateTimeOffset.UtcNow.ToUnixTimeMilliseconds();

        store.Append([Described.Event("A", "one")], token: null);

        var after = DateTimeOffset.UtcNow.ToUnixTimeMilliseconds();
        Assert.InRange(store.Query(Query.EventTypes("A")).Records[0].RecordedAt, before, after);
    }
}
