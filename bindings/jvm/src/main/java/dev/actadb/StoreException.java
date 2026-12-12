package dev.actadb;

/** The store could not read or write its storage file, or a record could not be encoded. */
public final class StoreException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    public StoreException(String message) {
        super(message);
    }
}
