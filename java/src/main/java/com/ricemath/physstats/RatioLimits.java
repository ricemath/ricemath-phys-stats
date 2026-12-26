package com.ricemath.physstats;

import java.lang.foreign.Arena;
import java.util.OptionalDouble;

/** Limits of a ratio of counts. The upper limit is empty, and the kind is {@code absent_limit}, when it does not exist. */
public final class RatioLimits {
    private RatioLimits() {}

    /** Limits of a ratio.
     * @param low lower limit
     * @param high upper limit; empty when it does not exist, never 0
     * @param kind {@code ok} or {@code absent_limit}
     */
    public record Limits(double low, OptionalDouble high, String kind) {}

    private static Limits run(String name, int first, int second, double exposureFirst,
                              double exposureSecond, double cl, int method, double priorA,
                              double priorB) {
        try (Arena arena = Arena.ofConfined()) {
            int[] status = new int[1];
            var out = Native.callWith(status, arena, name, Native.D, 2, first, second,
                exposureFirst, exposureSecond, cl, method, priorA, priorB);
            double low = out.getAtIndex(Native.D, 0);
            if (status[0] != 0) return new Limits(low, OptionalDouble.empty(), "absent_limit");
            return new Limits(low, OptionalDouble.of(out.getAtIndex(Native.D, 1)), "ok");
        }
    }

    /** Limits of the ratio of two counts, with the upper limit empty when it does not exist.
     * @param a first count
     * @param b second count
     * @param exposureA exposure of the first count
     * @param exposureB exposure of the second count
     * @param cl confidence level
     * @param method 0 exact, 1 wilson, 2 bayes
     * @param priorA prior for the first count
     * @param priorB prior for the second count
     * @return the limits and their kind
     * @throws PhysStatsException if the native library rejects the input
     */
    public static Limits count(int a, int b, double exposureA, double exposureB, double cl,
                               int method, double priorA, double priorB) {
        return run("count_ratio_interval", a, b, exposureA, exposureB, cl, method, priorA, priorB);
    }

    /** Limits of the hardness ratio; both limits exist, so the kind is {@code ok}.
     * @param hard hard count
     * @param soft soft count
     * @param exposureHard exposure of the hard count
     * @param exposureSoft exposure of the soft count
     * @param cl confidence level
     * @param method 0 exact, 1 wilson, 2 bayes
     * @param priorA prior for the hard count
     * @param priorB prior for the soft count
     * @return the limits and their kind
     * @throws PhysStatsException if the native library rejects the input
     */
    public static Limits hardness(int hard, int soft, double exposureHard, double exposureSoft,
                                  double cl, int method, double priorA, double priorB) {
        return run("hardness_ratio_interval", hard, soft, exposureHard, exposureSoft, cl, method,
            priorA, priorB);
    }
}
