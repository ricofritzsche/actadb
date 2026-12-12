package dev.actadb;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.nio.file.Files;
import java.util.List;
import org.junit.jupiter.api.Test;

class EventReaderTest {
    @Test
    void a_reader_beside_an_open_store_reads_all_types_in_the_order_of_their_positions() {
        try (var folder = new StorageFolder(); var store = EventStore.open(folder.file())) {
            store.append(List.of(Described.event("A", "one"), Described.event("B", "two")));

            try (var reader = EventReader.open(folder.file())) {
                store.append(List.of(Described.event("C", "three")));

                assertEquals("1 A one | 2 B two | 3 C three", Described.records(reader.recordsAfter(0, 10)));
                assertEquals("2 B two", Described.records(reader.recordsAfter(1, 1)));
                assertEquals("", Described.records(reader.recordsAfter(3, 10)));
            }
        }
    }

    @Test
    void a_reader_on_a_missing_file_throws_a_store_exception_and_creates_no_file() {
        try (var folder = new StorageFolder()) {
            var exception = assertThrows(StoreException.class, () -> EventReader.open(folder.file()));

            assertTrue(exception.getMessage().startsWith("record storage failed: "), exception.getMessage());
            assertFalse(Files.exists(folder.file()));
        }
    }

    @Test
    void a_negative_position_or_limit_throws_an_illegal_argument_exception() {
        try (var folder = new StorageFolder()) {
            EventStore.open(folder.file()).close();

            try (var reader = EventReader.open(folder.file())) {
                assertThrows(IllegalArgumentException.class, () -> reader.recordsAfter(-1, 10));
                assertThrows(IllegalArgumentException.class, () -> reader.recordsAfter(0, -1));
            }
        }
    }
}
