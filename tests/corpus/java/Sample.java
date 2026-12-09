/*
 * A sample that tries the corners of Java's syntax.
 */
package org.example.sample;

import java.util.*;
import static java.lang.Math.max;

/** Javadoc with a {@link List} and an @param tag. */
@SuppressWarnings({"unchecked", "rawtypes"})
public final class Sample<T extends Comparable<? super T>> implements Runnable {
    private static final long BIG = 0x7fff_ffffL;
    protected volatile double ratio = 1.5e-3d;
    int octal = 0777, binary = 0b1010_1010;
    char c = 'é', tab = '\t';
    String text = "line\n\"quoted\"", block = """
        A text block
        with "quotes"
        """;

    @Override
    public void run() {
        var list = new ArrayList<String>();
        label:
        for (int i = 0; i < 10; i++) {
            if (i % 2 == 0) continue label;
            switch (i) {
                case 1 -> list.add("one");
                default -> { break; }
            }
        }
        Object o = list;
        if (o instanceof List<?> l && !l.isEmpty()) {
            System.out.println(l.size() + max(1, 2));
        }
        Runnable r = () -> System.err.println(this);
        try {
            throw new IllegalStateException("x");
        } catch (RuntimeException | Error e) {
            assert e != null : "never";
        } finally {
            synchronized (this) { notifyAll(); }
        }
    }

    record Point(int x, int y) {}

    sealed interface Shape permits Circle {}
    non-sealed static class Circle implements Shape {}

    enum Color { RED, GREEN; }
}
