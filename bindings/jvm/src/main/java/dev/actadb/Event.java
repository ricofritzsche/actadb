package dev.actadb;

/** An event handed to the store: a type name and payload bytes. The store never opens the payload. */
public record Event(String eventType, byte[] payload) {
}
