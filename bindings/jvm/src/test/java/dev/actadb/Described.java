package dev.actadb;

import java.nio.charset.StandardCharsets;
import java.util.HexFormat;
import java.util.List;
import java.util.stream.Collectors;

/** Writes records as one line of text, so that a test compares them with a hand-written line. */
final class Described {
    private Described() {
    }

    /** Position, event type and payload of every record, such as "1 A one | 3 C three". */
    static String records(List<EventRecord> records) {
        return records.stream()
                .map(record -> record.position() + " " + record.eventType() + " "
                        + new String(record.payload(), StandardCharsets.UTF_8))
                .collect(Collectors.joining(" | "));
    }

    static Event event(String eventType, String payload) {
        return new Event(eventType, payload.getBytes(StandardCharsets.UTF_8));
    }

    /** Bytes as upper-case hexadecimal digits, such as "00FF0A00". */
    static String hex(byte[] bytes) {
        return HexFormat.of().withUpperCase().formatHex(bytes);
    }
}
