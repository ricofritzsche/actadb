package dev.actadb;

import java.util.List;
import java.util.TreeSet;

/** The event types to read. The store does not look into a payload. */
public final class Query {
    private final List<String> names;

    private Query(List<String> names) {
        this.names = names;
    }

    /** Names the event types of a query. It does not read the store. */
    public static Query eventTypes(String... names) {
        return new Query(List.copyOf(new TreeSet<>(List.of(names))));
    }

    List<String> names() {
        return names;
    }
}
