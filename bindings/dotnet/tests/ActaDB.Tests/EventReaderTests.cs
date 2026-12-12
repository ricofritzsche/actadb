using Xunit;

namespace ActaDB.Tests;

public class EventReaderTests
{
    [Fact]
    public void A_reader_beside_an_open_store_reads_all_types_in_the_order_of_their_positions()
    {
        using var folder = new StorageFolder();
        using var store = EventStore.Open(folder.File);
        store.Append([Described.Event("A", "one"), Described.Event("B", "two")], token: null);

        using var reader = EventReader.Open(folder.File);
        store.Append([Described.Event("C", "three")], token: null);

        Assert.Equal("1 A one | 2 B two | 3 C three", Described.Records(reader.RecordsAfter(0, limit: 10)));
        Assert.Equal("2 B two", Described.Records(reader.RecordsAfter(1, limit: 1)));
        Assert.Equal("", Described.Records(reader.RecordsAfter(3, limit: 10)));
    }

    [Fact]
    public void A_reader_on_a_missing_file_throws_a_store_exception_and_creates_no_file()
    {
        using var folder = new StorageFolder();

        var exception = Assert.Throws<StoreException>(() => EventReader.Open(folder.File));

        Assert.StartsWith("record storage failed: ", exception.Message);
        Assert.False(File.Exists(folder.File));
    }

    [Fact]
    public void A_negative_position_or_limit_throws_an_argument_exception()
    {
        using var folder = new StorageFolder();
        using var store = EventStore.Open(folder.File);
        using var reader = EventReader.Open(folder.File);

        Assert.Throws<ArgumentOutOfRangeException>(() => reader.RecordsAfter(-1, limit: 10));
        Assert.Throws<ArgumentOutOfRangeException>(() => reader.RecordsAfter(0, limit: -1));
    }
}
