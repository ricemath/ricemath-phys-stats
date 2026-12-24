package com.ricemath.physstats;

import java.util.List;

/** Checks of the measured value and uncertainty result types; no native library is needed. */
public final class MeasuredTest {
    private MeasuredTest() {}

    /** Run all checks.
     * @param args unused
     */
    public static void main(String[] args) {
        constructMeasuredAndExact();
        rejectInvalidStdDev();
        inspectAvailableResult();
        readUnavailableOutput();
        System.out.println("Java measured tests passed");
    }

    /** Scenario: Construct measured and exact inputs. */
    private static void constructMeasuredAndExact() {
        var m = new Measured(1.5, 0.25);
        require(m.value() == 1.5 && m.stdDev() == 0.25, "Measured keeps fields");
        var e = Measured.exact(-2.0);
        require(e.value() == -2.0 && e.stdDev() == 0.0, "exact has zero std dev");
        require(new Measured(1.0, 0.0).equals(Measured.exact(1.0)), "zero std dev is allowed");
    }

    /** Scenario: Reject invalid standard deviations. */
    private static void rejectInvalidStdDev() {
        for (double bad : new double[] {-1.0, -Double.MIN_VALUE, Double.POSITIVE_INFINITY,
                Double.NEGATIVE_INFINITY, Double.NaN}) {
            try {
                new Measured(1.0, bad);
                throw new AssertionError("Accepted std dev " + bad);
            } catch (PhysStatsException error) {
                require(error.kind() == PhysStatsException.Kind.BAD_STD_DEV, "Kind for " + bad);
                require("std_dev".equals(error.detail().field()), "Field for " + bad);
            }
        }
        require(PhysStatsException.Kind.BAD_STD_DEV.ordinal() == 6
            && PhysStatsException.Kind.BAD_CORRELATION.ordinal() == 7
            && PhysStatsException.Kind.UNAVAILABLE.ordinal() == 8, "ABI numbers of new kinds");
    }

    /** Scenario: Inspect an available result. */
    private static void inspectAvailableResult() {
        var warning = new UncertainResult.Warning(UncertainResult.Warning.Kind.NEAR_LIMIT, "rate");
        double[] gradient = {0.5, -1.0};
        var r = new UncertainResult(3.0, 0.1, gradient, List.of(warning));
        gradient[0] = 99.0;
        require(r.value() == 3.0 && r.stdDev() == 0.1, "value and std dev");
        require(r.gradient()[0] == 0.5 && r.gradient()[1] == -1.0, "gradient is copied");
        require(r.warnings().equals(List.of(warning)), "warnings");
        String text = r.toString();
        require(text.contains("near_limit") && text.contains("rate"), "toString names warning and input: " + text);
        var none = new UncertainResult(1.0, 0.0, new double[0], List.of());
        require(none.warnings().isEmpty() && !none.toString().contains("warning"), "no warning text");
        var output = UncertainOutput.available("p", r);
        require(output.isAvailable() && output.get().equals(r) && output.reason() == null, "available output");
    }

    /** Scenario: Read an unavailable output. */
    private static void readUnavailableOutput() {
        var output = UncertainOutput.unavailable("z", "derivative is not finite");
        require(!output.isAvailable(), "unavailable");
        try {
            output.get();
            throw new AssertionError("Read an unavailable output");
        } catch (PhysStatsException error) {
            require(error.kind() == PhysStatsException.Kind.UNAVAILABLE, "kind");
            require("z".equals(error.detail().field()), "output name");
            require("derivative is not finite".equals(error.detail().reason()), "reason");
        }
    }

    private static void require(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }
}
