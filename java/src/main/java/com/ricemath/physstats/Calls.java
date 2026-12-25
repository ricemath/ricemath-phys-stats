package com.ricemath.physstats;

import java.lang.foreign.Arena;

/** Shared call forms of the fraction and Cash functions. */
final class Calls {
    private Calls() {}

    static double real(String name, Object... inputs) {
        try (Arena arena = Arena.ofConfined()) {
            return Native.call(arena, name, Native.D, 1, inputs).get(Native.D, 0);
        }
    }

    static float realF32(String name, Object... inputs) {
        try (Arena arena = Arena.ofConfined()) {
            return Native.call(arena, name, Native.F, 1, inputs).get(Native.F, 0);
        }
    }

    static PhysStats.Interval pair(String name, Object... inputs) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, name, Native.D, 2, inputs);
            return new PhysStats.Interval(out.getAtIndex(Native.D, 0), out.getAtIndex(Native.D, 1));
        }
    }

    static PhysStats.IntervalF32 pairF32(String name, Object... inputs) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, name, Native.F, 2, inputs);
            return new PhysStats.IntervalF32(out.getAtIndex(Native.F, 0), out.getAtIndex(Native.F, 1));
        }
    }

    static void sameLength(int first, int second) {
        if (first != second) throw new IllegalArgumentException("the arrays must have the same length");
    }
}
