package dev.actadb;

import static org.junit.jupiter.api.Assertions.assertEquals;

import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.CyclicBarrier;
import org.junit.jupiter.api.Test;

class StorageFileTest {
    @Test
    void the_events_are_still_there_after_the_store_was_closed_and_opened_again() {
        try (var folder = new StorageFolder()) {
            try (var store = EventStore.open(folder.file())) {
                store.append(List.of(Described.event("A", "one")));
            }

            try (var opened = EventStore.open(folder.file())) {
                Commit commit = opened.append(List.of(Described.event("A", "two")));

                assertEquals(new Commit.Appended(2, 2), commit);
                assertEquals("1 A one | 2 A two", Described.records(opened.query(Query.eventTypes("A")).records()));
            }
        }
    }

    @Test
    void two_stores_on_the_same_file_continue_the_positions_of_each_other() {
        try (var folder = new StorageFolder();
                var one = EventStore.open(folder.file());
                var other = EventStore.open(folder.file())) {
            Commit first = one.append(List.of(Described.event("A", "one")));
            Commit second = other.append(List.of(Described.event("A", "two")));

            assertEquals(new Commit.Appended(1, 1), first);
            assertEquals(new Commit.Appended(2, 2), second);
        }
    }

    @Test
    void an_append_of_a_second_store_makes_the_token_of_an_earlier_read_conflict() {
        try (var folder = new StorageFolder();
                var one = EventStore.open(folder.file());
                var other = EventStore.open(folder.file())) {
            Selection selection = one.query(Query.eventTypes("A"));
            other.append(List.of(Described.event("A", "one")));

            Commit commit = one.append(List.of(Described.event("A", "two")), selection.token());

            assertEquals(new Commit.Conflict(), commit);
        }
    }

    @Test
    void eight_threads_with_tokens_of_the_same_state_store_exactly_one_append() throws Exception {
        try (var folder = new StorageFolder(); var store = EventStore.open(folder.file())) {
            var tokens = new ArrayList<ContextToken>();
            for (int index = 0; index < 8; index++) {
                tokens.add(store.query(Query.eventTypes("A")).token());
            }
            var commits = new Commit[8];
            var start = new CyclicBarrier(8);
            var threads = new ArrayList<Thread>();
            for (int index = 0; index < 8; index++) {
                int thread = index;
                threads.add(new Thread(() -> {
                    try {
                        start.await();
                    } catch (Exception interrupted) {
                        throw new IllegalStateException(interrupted);
                    }
                    commits[thread] = store.append(
                            List.of(Described.event("A", "thread " + thread)), tokens.get(thread));
                }));
            }
            for (Thread thread : threads) {
                thread.start();
            }
            for (Thread thread : threads) {
                thread.join();
            }

            long appended = List.of(commits).stream().filter(commit -> commit instanceof Commit.Appended).count();
            long conflicts = List.of(commits).stream().filter(commit -> commit instanceof Commit.Conflict).count();
            assertEquals("1 appended, 7 conflicts", appended + " appended, " + conflicts + " conflicts");
            assertEquals(1, store.query(Query.eventTypes("A")).records().size());
        }
    }
}
