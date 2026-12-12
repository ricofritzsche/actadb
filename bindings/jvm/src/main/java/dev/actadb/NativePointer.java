package dev.actadb;

import com.sun.jna.Pointer;
import java.lang.ref.Cleaner;
import java.lang.ref.Reference;
import java.util.concurrent.locks.ReentrantReadWriteLock;
import java.util.function.Consumer;
import java.util.function.Function;

/**
 * A pointer that the native library handed out, with the function that gives it back. The pointer is
 * given back once: by {@link #giveBack()}, or when this object is no longer referenced.
 */
final class NativePointer {
    private static final Cleaner CLEANER = Cleaner.create();

    private final Owned owned;
    private final Cleaner.Cleanable cleanable;

    NativePointer(Pointer pointer, Consumer<Pointer> giveBack, String gone) {
        owned = new Owned(pointer, giveBack, gone);
        cleanable = CLEANER.register(this, owned);
    }

    /**
     * Runs a call with the pointer. Several threads can do this at the same time. It throws an
     * {@link IllegalStateException} when the pointer was given back or taken before.
     */
    <T> T use(Function<Pointer, T> call) {
        try {
            return owned.use(call);
        } finally {
            Reference.reachabilityFence(this);
        }
    }

    /** Hands the pointer out and keeps nothing. It returns null when the pointer is no longer here. */
    Pointer take() {
        return owned.take();
    }

    /** Gives the pointer back to the native library, after the calls that still use it. */
    void giveBack() {
        cleanable.clean();
    }

    /** What stays when the object above is no longer referenced. It must not refer to that object. */
    private static final class Owned implements Runnable {
        private final ReentrantReadWriteLock lock = new ReentrantReadWriteLock();
        private final Consumer<Pointer> giveBack;
        private final String gone;
        private Pointer pointer;

        Owned(Pointer pointer, Consumer<Pointer> giveBack, String gone) {
            this.pointer = pointer;
            this.giveBack = giveBack;
            this.gone = gone;
        }

        <T> T use(Function<Pointer, T> call) {
            lock.readLock().lock();
            try {
                if (pointer == null) {
                    throw new IllegalStateException(gone);
                }
                return call.apply(pointer);
            } finally {
                lock.readLock().unlock();
            }
        }

        Pointer take() {
            lock.writeLock().lock();
            try {
                Pointer taken = pointer;
                pointer = null;
                return taken;
            } finally {
                lock.writeLock().unlock();
            }
        }

        @Override
        public void run() {
            Pointer taken = take();
            if (taken != null) {
                giveBack.accept(taken);
            }
        }
    }
}
