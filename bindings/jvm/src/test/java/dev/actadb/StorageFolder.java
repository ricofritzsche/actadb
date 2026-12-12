package dev.actadb;

import java.io.IOException;
import java.io.UncheckedIOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Comparator;

/** A folder of its own for the storage file of one test. It is removed at the end of the test. */
final class StorageFolder implements AutoCloseable {
    private final Path folder;

    StorageFolder() {
        try {
            folder = Files.createTempDirectory("actadb-tests-");
        } catch (IOException failed) {
            throw new UncheckedIOException(failed);
        }
    }

    Path file() {
        return folder.resolve("events.redb");
    }

    Path folder() {
        return folder;
    }

    @Override
    public void close() {
        try (var paths = Files.walk(folder)) {
            paths.sorted(Comparator.reverseOrder()).forEach(path -> path.toFile().delete());
        } catch (IOException failed) {
            throw new UncheckedIOException(failed);
        }
    }
}
