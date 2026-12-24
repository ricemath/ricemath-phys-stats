package com.ricemath.physstats;

import java.util.Arrays;
import java.util.List;
import java.util.Objects;

/** A result with its standard deviation, its gradient and its warnings.
 * @param value the value, equal to the plain result
 * @param stdDev the standard deviation
 * @param gradient the partial derivatives with respect to the inputs (copied)
 * @param warnings the warnings (copied, may be empty)
 */
public record UncertainResult(double value, double stdDev, double[] gradient, List<Warning> warnings) {
    /** A warning that names the input.
     * @param kind the warning kind
     * @param input the input name
     */
    public record Warning(Kind kind, String input) {
        /** Warning categories. */
        public enum Kind {
            /** The value plus or minus two standard deviations leaves the range of the input. */ NEAR_LIMIT
        }

        /** Check the fields.
         */
        public Warning {
            Objects.requireNonNull(kind, "kind");
            Objects.requireNonNull(input, "input");
        }

        @Override
        public String toString() { return kind.name().toLowerCase(java.util.Locale.ROOT) + ": " + input; }
    }

    /** Copy the arrays and lists. */
    public UncertainResult {
        gradient = gradient.clone();
        warnings = List.copyOf(warnings);
    }

    /** Return a copy of the gradient.
     * @return partial derivatives
     */
    @Override
    public double[] gradient() { return gradient.clone(); }

    @Override
    public boolean equals(Object other) {
        return other instanceof UncertainResult r && Double.compare(value, r.value) == 0
            && Double.compare(stdDev, r.stdDev) == 0 && Arrays.equals(gradient, r.gradient)
            && warnings.equals(r.warnings);
    }

    @Override
    public int hashCode() { return Objects.hash(value, stdDev, Arrays.hashCode(gradient), warnings); }

    @Override
    public String toString() {
        var text = new StringBuilder().append(value).append(" +/- ").append(stdDev)
            .append(" gradient=").append(Arrays.toString(gradient));
        for (Warning w : warnings) text.append(" (warning: ").append(w).append(')');
        return text.toString();
    }
}
