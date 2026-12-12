using Xunit;

namespace ActaDB.Tests;

public class StorageFileTests
{
    [Fact]
    public void The_events_are_still_there_after_the_store_was_closed_and_opened_again()
    {
        using var folder = new StorageFolder();
        using (var store = EventStore.Open(folder.File))
        {
            store.Append([Described.Event("A", "one")], token: null);
        }

        using var opened = EventStore.Open(folder.File);
        var commit = opened.Append([Described.Event("A", "two")], token: null);

        Assert.Equal(new Commit.Appended(2, 2), commit);
        Assert.Equal("1 A one | 2 A two", Described.Records(opened.Query(Query.EventTypes("A")).Records));
    }

    [Fact]
    public void Two_stores_on_the_same_file_continue_the_positions_of_each_other()
    {
        using var folder = new StorageFolder();
        using var one = EventStore.Open(folder.File);
        using var other = EventStore.Open(folder.File);

        var first = one.Append([Described.Event("A", "one")], token: null);
        var second = other.Append([Described.Event("A", "two")], token: null);

        Assert.Equal(new Commit.Appended(1, 1), first);
        Assert.Equal(new Commit.Appended(2, 2), second);
    }

    [Fact]
    public void An_append_of_a_second_store_makes_the_token_of_an_earlier_read_conflict()
    {
        using var folder = new StorageFolder();
        using var one = EventStore.Open(folder.File);
        using var other = EventStore.Open(folder.File);
        var selection = one.Query(Query.EventTypes("A"));
        other.Append([Described.Event("A", "one")], token: null);

        var commit = one.Append([Described.Event("A", "two")], selection.Token);

        Assert.Equal(new Commit.Conflict(), commit);
    }

    [Fact]
    public void Eight_threads_with_tokens_of_the_same_state_store_exactly_one_append()
    {
        using var folder = new StorageFolder();
        using var store = EventStore.Open(folder.File);
        var tokens = Enumerable.Range(0, 8).Select(_ => store.Query(Query.EventTypes("A")).Token).ToArray();
        var commits = new Commit[8];
        using var start = new Barrier(8);

        var threads = Enumerable.Range(0, 8).Select(index => new Thread(() =>
        {
            start.SignalAndWait();
            commits[index] = store.Append([Described.Event("A", $"thread {index}")], tokens[index]);
        })).ToArray();
        foreach (var thread in threads) thread.Start();
        foreach (var thread in threads) thread.Join();

        var appended = commits.Count(commit => commit is Commit.Appended);
        var conflicts = commits.Count(commit => commit is Commit.Conflict);
        Assert.Equal("1 appended, 7 conflicts", $"{appended} appended, {conflicts} conflicts");
        Assert.Single(store.Query(Query.EventTypes("A")).Records);
    }
}
