package dev.actadb;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.List;
import org.junit.jupiter.api.Test;

class EventStoreTest {
    @Test
    void an_append_returns_the_positions_of_its_events() {
        try (var folder = new StorageFolder(); var store = EventStore.open(folder.file())) {
            Commit first = store.append(List.of(Described.event("A", "one"), Described.event("B", "two")));
            Commit second = store.append(List.of(Described.event("A", "three")));

            assertEquals(new Commit.Appended(1, 2), first);
            assertEquals(new Commit.Appended(3, 3), second);
        }
    }

    @Test
    void a_query_returns_the_events_of_its_types_in_the_order_of_their_positions() {
        try (var folder = new StorageFolder(); var store = EventStore.open(folder.file())) {
            store.append(List.of(
                    Described.event("A", "one"), Described.event("B", "two"), Described.event("C", "three")));

            Selection selection = store.query(Query.eventTypes("C", "A"));

            assertEquals("1 A one | 3 C three", Described.records(selection.records()));
        }
    }

    @Test
    void an_append_with_a_token_is_refused_when_a_queried_event_was_stored_in_between() {
        try (var folder = new StorageFolder(); var store = EventStore.open(folder.file())) {
            Selection selection = store.query(Query.eventTypes("A"));
            store.append(List.of(Described.event("A", "one")));

            Commit commit = store.append(List.of(Described.event("A", "two")), selection.token());

            assertEquals(new Commit.Conflict(), commit);
            assertEquals("1 A one", Described.records(store.query(Query.eventTypes("A")).records()));
        }
    }

    @Test
    void an_append_with_a_token_is_stored_when_only_other_event_types_were_stored_in_between() {
        try (var folder = new StorageFolder(); var store = EventStore.open(folder.file())) {
            Selection selection = store.query(Query.eventTypes("A"));
            store.append(List.of(Described.event("B", "one")));

            Commit commit = store.append(List.of(Described.event("A", "two")), selection.token());

            assertEquals(new Commit.Appended(2, 2), commit);
        }
    }

    @Test
    void a_query_after_a_checkpoint_returns_only_the_new_events_of_its_types() {
        try (var folder = new StorageFolder(); var store = EventStore.open(folder.file())) {
            store.append(List.of(Described.event("A", "one")));
            Selection first = store.query(Query.eventTypes("A"));
            store.append(List.of(Described.event("B", "two"), Described.event("A", "three")));

            Selection second = store.queryAfter(first.checkpoint());

            assertEquals("3 A three", Described.records(second.records()));
        }
    }

    @Test
    void a_checkpoint_can_be_used_for_more_than_one_read() {
        try (var folder = new StorageFolder(); var store = EventStore.open(folder.file())) {
            Selection first = store.query(Query.eventTypes("A"));
            store.append(List.of(Described.event("A", "one")));

            Selection second = store.queryAfter(first.checkpoint());
            Selection third = store.queryAfter(first.checkpoint());

            assertEquals("1 A one", Described.records(second.records()));
            assertEquals("1 A one", Described.records(third.records()));
        }
    }

    @Test
    void the_token_of_a_query_after_a_checkpoint_is_refused_like_the_token_of_a_query() {
        try (var folder = new StorageFolder(); var store = EventStore.open(folder.file())) {
            Selection first = store.query(Query.eventTypes("A"));
            Selection second = store.queryAfter(first.checkpoint());
            store.append(List.of(Described.event("A", "one")));

            Commit commit = store.append(List.of(Described.event("A", "two")), second.token());

            assertEquals(new Commit.Conflict(), commit);
        }
    }

    @Test
    void a_payload_comes_back_with_the_same_bytes() {
        try (var folder = new StorageFolder(); var store = EventStore.open(folder.file())) {
            store.append(List.of(
                    new Event("Bytes", new byte[] {0, (byte) 255, 10, 0}), new Event("Bytes", new byte[0])));

            List<EventRecord> records = store.query(Query.eventTypes("Bytes")).records();

            assertEquals("00FF0A00", Described.hex(records.get(0).payload()));
            assertEquals("", Described.hex(records.get(1).payload()));
        }
    }

    @Test
    void an_event_type_with_characters_outside_ascii_comes_back_unchanged() {
        try (var folder = new StorageFolder(); var store = EventStore.open(folder.file())) {
            store.append(List.of(Described.event("Größe geändert", "one")));

            List<EventRecord> records = store.query(Query.eventTypes("Größe geändert")).records();

            assertEquals("1 Größe geändert one", Described.records(records));
        }
    }

    @Test
    void the_store_sets_the_recorded_time_of_an_event() {
        try (var folder = new StorageFolder(); var store = EventStore.open(folder.file())) {
            long before = System.currentTimeMillis();

            store.append(List.of(Described.event("A", "one")));

            long after = System.currentTimeMillis();
            long recordedAt = store.query(Query.eventTypes("A")).records().get(0).recordedAt();
            assertTrue(before <= recordedAt && recordedAt <= after, before + " <= " + recordedAt + " <= " + after);
        }
    }
}
