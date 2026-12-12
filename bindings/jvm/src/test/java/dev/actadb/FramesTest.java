package dev.actadb;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;

import com.sun.jna.Memory;
import java.util.HexFormat;
import java.util.List;
import org.junit.jupiter.api.Test;

/** The frames carry the same bytes as in the tests of the crate actadb-ffi. */
class FramesTest {
    @Test
    void a_names_frame_holds_one_text_field_per_name() {
        byte[] frame = Frames.names(List.of("A", "BC"));

        assertEquals("01000000" + "41" + "02000000" + "4243", Described.hex(frame));
    }

    @Test
    void a_names_frame_without_names_is_empty() {
        assertEquals("", Described.hex(Frames.names(List.of())));
    }

    @Test
    void an_events_frame_holds_a_type_field_and_a_payload_field_per_event() {
        byte[] frame = Frames.events(List.of(new Event("A", new byte[] {7, 8}), new Event("B", new byte[0])));

        assertEquals(
                "01000000" + "41" + "02000000" + "0708" + "01000000" + "42" + "00000000", Described.hex(frame));
    }

    @Test
    void a_records_frame_of_26_literal_bytes_is_one_record() {
        Memory frame = memory("0100000000000000" + "0200000000000000" + "01000000" + "41" + "01000000" + "FF");

        List<EventRecord> records = Frames.records(frame, frame.size());

        assertEquals(1, records.size());
        assertEquals(1, records.get(0).position());
        assertEquals(2, records.get(0).recordedAt());
        assertEquals("A", records.get(0).eventType());
        assertEquals("FF", Described.hex(records.get(0).payload()));
    }

    @Test
    void a_records_frame_that_is_cut_off_throws_a_store_exception() {
        Memory frame = memory("0100000000000000" + "0200000000000000" + "05000000" + "41");

        var exception = assertThrows(StoreException.class, () -> Frames.records(frame, frame.size()));

        assertEquals("The native library returned a records frame that cannot be read.", exception.getMessage());
    }

    @Test
    void a_record_that_a_window_cuts_off_is_read_in_the_next_window() {
        Memory frame = memory(
                "0100000000000000" + "0200000000000000" + "01000000" + "41" + "01000000" + "FF"
                        + "0300000000000000" + "0400000000000000" + "01000000" + "42" + "02000000" + "0708");

        List<EventRecord> records = Frames.records(frame, frame.size(), 30);

        assertEquals(2, records.size());
        assertEquals(3, records.get(1).position());
        assertEquals(4, records.get(1).recordedAt());
        assertEquals("B", records.get(1).eventType());
        assertEquals("0708", Described.hex(records.get(1).payload()));
    }

    private static Memory memory(String hex) {
        byte[] bytes = HexFormat.of().parseHex(hex);
        var memory = new Memory(bytes.length);
        memory.write(0, bytes, 0, bytes.length);
        return memory;
    }
}
