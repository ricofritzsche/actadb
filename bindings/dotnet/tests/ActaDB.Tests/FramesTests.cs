using ActaDB.Interop;
using Xunit;

namespace ActaDB.Tests;

/// The frames carry the same bytes as in the tests of the crate actadb-ffi.
public class FramesTests
{
    [Fact]
    public void A_names_frame_holds_one_text_field_per_name()
    {
        var frame = Frames.Names(["A", "BC"]);

        Assert.Equal("01000000" + "41" + "02000000" + "4243", Convert.ToHexString(frame));
    }

    [Fact]
    public void A_names_frame_without_names_is_empty()
    {
        Assert.Equal("", Convert.ToHexString(Frames.Names([])));
    }

    [Fact]
    public void An_events_frame_holds_a_type_field_and_a_payload_field_per_event()
    {
        var frame = Frames.Events([new Event("A", [7, 8]), new Event("B", [])]);

        Assert.Equal("01000000" + "41" + "02000000" + "0708" + "01000000" + "42" + "00000000", Convert.ToHexString(frame));
    }

    [Fact]
    public unsafe void A_records_frame_of_26_literal_bytes_is_one_record()
    {
        var frame = Convert.FromHexString("0100000000000000" + "0200000000000000" + "01000000" + "41" + "01000000" + "FF");

        List<EventRecord> records;
        fixed (byte* pointer = frame)
        {
            records = Frames.Records(pointer, (nuint)frame.Length);
        }

        var record = Assert.Single(records);
        Assert.Equal(1, record.Position);
        Assert.Equal(2, record.RecordedAt);
        Assert.Equal("A", record.EventType);
        Assert.Equal("FF", Convert.ToHexString(record.Payload));
    }

    [Fact]
    public unsafe void A_records_frame_that_is_cut_off_throws_a_store_exception()
    {
        var frame = Convert.FromHexString("0100000000000000" + "0200000000000000" + "05000000" + "41");

        var exception = Assert.Throws<StoreException>(() =>
        {
            fixed (byte* pointer = frame)
            {
                Frames.Records(pointer, (nuint)frame.Length);
            }
        });

        Assert.Equal("The native library returned a records frame that cannot be read.", exception.Message);
    }
}
