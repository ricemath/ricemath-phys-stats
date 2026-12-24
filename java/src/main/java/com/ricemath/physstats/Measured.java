package com.ricemath.physstats;

/** An input number with its standard deviation.
 * @param value the measured value
 * @param stdDev the standard deviation, finite and not negative
 */
public record Measured(double value, double stdDev) {
    /** Check the standard deviation.
     * @throws PhysStatsException with kind BAD_STD_DEV when stdDev is negative, infinite or NaN
     */
    public Measured {
        if (!(Double.isFinite(stdDev) && stdDev >= 0.0)) {
            throw new PhysStatsException(PhysStatsException.Kind.BAD_STD_DEV,
                new PhysStatsException.Detail(PhysStatsException.Kind.BAD_STD_DEV.ordinal(), 0, 0, 0, 0,
                    0.0, stdDev, "std_dev", "std_dev is negative, infinite or NaN"));
        }
    }

    /** Make an exact number.
     * @param x the value
     * @return a measured value with standard deviation 0
     */
    public static Measured exact(double x) { return new Measured(x, 0.0); }
}
