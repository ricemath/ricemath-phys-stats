package com.ricemath.physstats;

/** A failure reported by the native statistics library. */
public final class PhysStatsException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** Native error categories, in ABI order. */
    public enum Kind {
        /** Successful operation. */ OK,
        /** Invalid numerical input. */ INVALID_INPUT,
        /** No numerical value exists. */ NO_VALUE,
        /** Missing native pointer. */ NULL_POINTER,
        /** Native panic was caught. */ PANIC,
        /** Unrecognised native error. */ UNKNOWN_ERROR,
        /** Standard deviation is negative, infinite or NaN (uncertainty ABI kind 6). */ BAD_STD_DEV,
        /** Correlation matrix is not valid (uncertainty ABI kind 7). */ BAD_CORRELATION,
        /** Output has no valid uncertainty (uncertainty ABI kind 8). */ UNAVAILABLE
    }

    /** Caller-owned C error detail copied into Java values.
     * The set mask identifies present fields: expected=1, found=2, index=4,
     * expectedValue=8 and foundValue=16. Unsigned integers use Java long bits.
     * @param code complete native detail code
     * @param set populated numeric fields
     * @param expected expected integer
     * @param found observed integer
     * @param index failing index
     * @param expectedValue expected real value
     * @param foundValue observed real value
     * @param field core input name
     * @param reason failure explanation
     */
    public record Detail(int code, int set, long expected, long found, long index,
                         double expectedValue, double foundValue, String field, String reason) implements java.io.Serializable {}

    /** Native error category. */
    private final Kind kind;
    /** Complete copied native detail. */
    private final Detail detail;

    PhysStatsException(Kind kind, Detail detail) {
        super(kind + ": " + detail);
        this.kind = kind;
        this.detail = detail;
    }

    /** Return the error category.
     * @return native error category
     */
    public Kind kind() { return kind; }

    /** Return all native error fields.
     * @return copied error detail, valid after the call
     */
    public Detail detail() { return detail; }
}
