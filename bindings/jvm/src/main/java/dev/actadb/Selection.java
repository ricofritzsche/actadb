package dev.actadb;

import java.util.List;

/**
 * The matching records in the order of their positions, with the token and the checkpoint of the same read.
 */
public record Selection(List<EventRecord> records, ContextToken token, Checkpoint checkpoint) {
}
