package com.ricemath.physstats;

import java.util.Objects;

/** One output of a function: an uncertain result, or an unavailable output with its reason. */
public final class UncertainOutput {
    /** Output name. */
    private final String name;
    /** Result, null when unavailable. */
    private final UncertainResult result;
    /** Reason, null when available. */
    private final String reason;

    private UncertainOutput(String name, UncertainResult result, String reason) {
        this.name = Objects.requireNonNull(name, "name");
        this.result = result;
        this.reason = reason;
    }

    /** Make an available output.
     * @param name output name
     * @param result its result
     * @return the output
     */
    public static UncertainOutput available(String name, UncertainResult result) {
        return new UncertainOutput(name, Objects.requireNonNull(result, "result"), null);
    }

    /** Make an unavailable output.
     * @param name output name
     * @param reason why it has no valid uncertainty
     * @return the output
     */
    public static UncertainOutput unavailable(String name, String reason) {
        return new UncertainOutput(name, null, Objects.requireNonNull(reason, "reason"));
    }

    /** Return the output name.
     * @return the name
     */
    public String name() { return name; }

    /** Check the availability.
     * @return true when the output has a result
     */
    public boolean isAvailable() { return result != null; }

    /** Return the reason for an unavailable output.
     * @return the reason, or null when available
     */
    public String reason() { return reason; }

    /** Read the result.
     * @return the result
     * @throws PhysStatsException with kind UNAVAILABLE, naming the output and the reason, when unavailable
     */
    public UncertainResult get() {
        if (result == null) {
            throw new PhysStatsException(PhysStatsException.Kind.UNAVAILABLE,
                new PhysStatsException.Detail(PhysStatsException.Kind.UNAVAILABLE.ordinal(), 0, 0, 0, 0,
                    0.0, 0.0, name, reason));
        }
        return result;
    }

    @Override
    public String toString() { return result != null ? name + ": " + result : name + ": unavailable: " + reason; }
}
