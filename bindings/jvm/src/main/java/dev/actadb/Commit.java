package dev.actadb;

/** The answer to an append: the positions that were stored, or a conflict that stored nothing. */
public sealed interface Commit {

    /** The events were stored at these positions. */
    record Appended(long firstPosition, long lastPosition) implements Commit {
    }

    /** An event of the queried types was stored after the read of the token. Nothing was stored. */
    record Conflict() implements Commit {
    }
}
