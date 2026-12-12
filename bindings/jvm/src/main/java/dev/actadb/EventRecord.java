package dev.actadb;

/**
 * An event kept by the store. The store sets the position and the recorded time
 * (milliseconds since the Unix epoch in UTC).
 */
public record EventRecord(long position, long recordedAt, String eventType, byte[] payload) {
}
