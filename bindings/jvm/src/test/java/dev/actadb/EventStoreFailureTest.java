package dev.actadb;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.nio.file.Path;
import java.util.List;
import org.junit.jupiter.api.Test;

class EventStoreFailureTest {
    @Test
    void a_query_without_event_types_throws_an_illegal_argument_exception() {
        try (var folder = new StorageFolder(); var store = EventStore.open(folder.file())) {
            var exception = assertThrows(IllegalArgumentException.class, () -> store.query(Query.eventTypes()));

            assertEquals("A query needs at least one event type.", exception.getMessage());
        }
    }

    @Test
    void an_append_without_events_throws_an_illegal_argument_exception() {
        try (var folder = new StorageFolder(); var store = EventStore.open(folder.file())) {
            var exception = assertThrows(IllegalArgumentException.class, () -> store.append(List.of()));

            assertEquals("An append needs at least one event.", exception.getMessage());
        }
    }

    @Test
    void a_token_serves_one_append_and_a_second_use_throws() {
        try (var folder = new StorageFolder(); var store = EventStore.open(folder.file())) {
            Selection selection = store.query(Query.eventTypes("A"));
            store.append(List.of(Described.event("A", "one")), selection.token());

            var exception = assertThrows(
                    IllegalStateException.class,
                    () -> store.append(List.of(Described.event("A", "two")), selection.token()));

            assertEquals("A token serves one append, and this token was already used.", exception.getMessage());
            assertEquals("1 A one", Described.records(store.query(Query.eventTypes("A")).records()));
        }
    }

    @Test
    void a_storage_file_in_a_missing_folder_throws_a_store_exception() {
        try (var folder = new StorageFolder()) {
            Path path = folder.folder().resolve("missing").resolve("events.redb");

            var exception = assertThrows(StoreException.class, () -> EventStore.open(path));

            assertTrue(exception.getMessage().startsWith("record storage failed: "), exception.getMessage());
        }
    }

    @Test
    void a_closed_store_throws_an_illegal_state_exception() {
        try (var folder = new StorageFolder()) {
            EventStore store = EventStore.open(folder.file());
            Selection selection = store.query(Query.eventTypes("A"));
            store.close();
            store.close();
            List<Event> events = List.of(Described.event("A", "one"));

            var query = assertThrows(IllegalStateException.class, () -> store.query(Query.eventTypes("A")));
            var after = assertThrows(IllegalStateException.class, () -> store.queryAfter(selection.checkpoint()));
            var append = assertThrows(IllegalStateException.class, () -> store.append(events, selection.token()));

            assertEquals("The store is closed.", query.getMessage());
            assertEquals("The store is closed.", after.getMessage());
            assertEquals("The store is closed.", append.getMessage());
        }
    }
}
