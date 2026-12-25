package com.ricemath.physstats;

import static com.ricemath.physstats.Calls.pair;
import static com.ricemath.physstats.Calls.pairF32;
import static com.ricemath.physstats.Calls.real;
import static com.ricemath.physstats.Calls.realF32;
import static com.ricemath.physstats.Calls.sameLength;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.util.List;

/** Counting experiment statistics through the C library.
 * Counts and means are expected event counts; probabilities and ratios are dimensionless.
 * Significances are one-sided Gaussian standard deviations. Each call owns a confined arena.
 * Calls are thread safe wherever the corresponding C entry point is thread safe.
 * See the Java user page for domains, units and numerical methods.
 */
public final class PhysStats {
    private PhysStats() {}

    /** Numerical result copied from native storage.
     * @param p p component
     * @param z z component
     */
    public record PValueZ(double p, double z) {}

    /** Numerical result copied from native storage.
     * @param p p component
     * @param z z component
     */
    public record PValueZF32(float p, float z) {}

    /** Numerical result copied from native storage.
     * @param lower lower component
     * @param upper upper component
     */
    public record Interval(double lower, double upper) {}

    /** Numerical result copied from native storage.
     * @param lower lower component
     * @param upper upper component
     */
    public record IntervalF32(float lower, float upper) {}

    /** Numerical result copied from native storage.
     * @param lower lower component
     * @param upper upper component
     */
    public record CountInterval(int lower, int upper) {}

    /** Numerical result copied from native storage.
     * @param clsb clsb component
     * @param clb clb component
     * @param cls cls component
     */
    public record ClsValues(double clsb, double clb, double cls) {}

    /** Numerical result copied from native storage.
     * @param clsb clsb component
     * @param clb clb component
     * @param cls cls component
     */
    public record ClsValuesF32(float clsb, float clb, float cls) {}

    /** Numerical result copied from native storage.
     * @param minusTwoSigma minusTwoSigma component
     * @param minusOneSigma minusOneSigma component
     * @param median median component
     * @param plusOneSigma plusOneSigma component
     * @param plusTwoSigma plusTwoSigma component
     */
    public record ExpectedLimits(double minusTwoSigma, double minusOneSigma, double median, double plusOneSigma, double plusTwoSigma) {}

    /** Numerical result copied from native storage.
     * @param minusTwoSigma minusTwoSigma component
     * @param minusOneSigma minusOneSigma component
     * @param median median component
     * @param plusOneSigma plusOneSigma component
     * @param plusTwoSigma plusTwoSigma component
     */
    public record ExpectedLimitsF32(float minusTwoSigma, float minusOneSigma, float median, float plusOneSigma, float plusTwoSigma) {}

    /** Return the C library version.
     * @return version string
     */
    public static String version() { return Native.string("version"); }

    /** Classify a native error detail code.
     * @param code complete error detail code
     * @return error category
     */
    public static PhysStatsException.Kind errorKind(int code) {
        return Native.kind((int) Native.invoke("error_kind", FunctionDescriptor.of(Native.I, Native.I), code));
    }

    /** Name a native error category.
     * @param code complete error detail code
     * @return category name from the C library
     */
    public static String errorKindName(int code) { return Native.string("error_kind_name", code); }

    /** Median discovery significance in Gaussian standard deviations.
     * @param s s input; see the Java user page for its domain and units
     * @param b b input; see the Java user page for its domain and units
     * @return double result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static double asimovDiscoveryZ(double s, double b) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "asimov_discovery_z", Native.D, 1, s, b);
            return out.getAtIndex(Native.D, 0);
        }
    }

    /** Median discovery significance in Gaussian standard deviations.
     * @param s s input; see the Java user page for its domain and units
     * @param b b input; see the Java user page for its domain and units
     * @return float result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static float asimovDiscoveryZ(float s, float b) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "asimov_discovery_z_f32", Native.F, 1, s, b);
            return out.getAtIndex(Native.F, 0);
        }
    }

    /** Median discovery significance with background uncertainty.
     * @param s s input; see the Java user page for its domain and units
     * @param b b input; see the Java user page for its domain and units
     * @param sigmaB sigmaB input; see the Java user page for its domain and units
     * @return double result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static double asimovDiscoveryZUnc(double s, double b, double sigmaB) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "asimov_discovery_z_unc", Native.D, 1, s, b, sigmaB);
            return out.getAtIndex(Native.D, 0);
        }
    }

    /** Median discovery significance with background uncertainty.
     * @param s s input; see the Java user page for its domain and units
     * @param b b input; see the Java user page for its domain and units
     * @param sigmaB sigmaB input; see the Java user page for its domain and units
     * @return float result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static float asimovDiscoveryZUnc(float s, float b, float sigmaB) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "asimov_discovery_z_unc_f32", Native.F, 1, s, b, sigmaB);
            return out.getAtIndex(Native.F, 0);
        }
    }

    /** Median exclusion significance.
     * @param s s input; see the Java user page for its domain and units
     * @param b b input; see the Java user page for its domain and units
     * @return double result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static double asimovExclusionZ(double s, double b) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "asimov_exclusion_z", Native.D, 1, s, b);
            return out.getAtIndex(Native.D, 0);
        }
    }

    /** Median exclusion significance.
     * @param s s input; see the Java user page for its domain and units
     * @param b b input; see the Java user page for its domain and units
     * @return float result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static float asimovExclusionZ(float s, float b) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "asimov_exclusion_z_f32", Native.F, 1, s, b);
            return out.getAtIndex(Native.F, 0);
        }
    }

    /** Standard normal upper tail.
     * @param z z input; see the Java user page for its domain and units
     * @return double result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static double normalSf(double z) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "normal_sf", Native.D, 1, z);
            return out.getAtIndex(Native.D, 0);
        }
    }

    /** Standard normal upper tail.
     * @param z z input; see the Java user page for its domain and units
     * @return float result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static float normalSf(float z) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "normal_sf_f32", Native.F, 1, z);
            return out.getAtIndex(Native.F, 0);
        }
    }

    /** Standard normal distribution function.
     * @param z z input; see the Java user page for its domain and units
     * @return double result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static double normalCdf(double z) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "normal_cdf", Native.D, 1, z);
            return out.getAtIndex(Native.D, 0);
        }
    }

    /** Standard normal distribution function.
     * @param z z input; see the Java user page for its domain and units
     * @return float result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static float normalCdf(float z) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "normal_cdf_f32", Native.F, 1, z);
            return out.getAtIndex(Native.F, 0);
        }
    }

    /** One-sided Gaussian significance of a p-value.
     * @param p p input; see the Java user page for its domain and units
     * @return double result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static double zFromP(double p) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "z_from_p", Native.D, 1, p);
            return out.getAtIndex(Native.D, 0);
        }
    }

    /** One-sided Gaussian significance of a p-value.
     * @param p p input; see the Java user page for its domain and units
     * @return float result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static float zFromP(float p) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "z_from_p_f32", Native.F, 1, p);
            return out.getAtIndex(Native.F, 0);
        }
    }

    /** Half-chi-square p-value and significance; out points to [p, z].
     * @param q q input; see the Java user page for its domain and units
     * @return PValueZ result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static PValueZ pValueFromQ(double q) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "p_value_from_q", Native.D, 2, q);
            return new PValueZ(out.getAtIndex(Native.D, 0), out.getAtIndex(Native.D, 1));
        }
    }

    /** Half-chi-square p-value and significance; out points to [p, z].
     * @param q q input; see the Java user page for its domain and units
     * @return PValueZF32 result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static PValueZF32 pValueFromQ(float q) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "p_value_from_q_f32", Native.F, 2, q);
            return new PValueZF32(out.getAtIndex(Native.F, 0), out.getAtIndex(Native.F, 1));
        }
    }

    /** Boundary-adjusted p-value and significance; out points to [p, z].
     * @param q q input; see the Java user page for its domain and units
     * @param muOverSigma muOverSigma input; see the Java user page for its domain and units
     * @return PValueZ result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static PValueZ pValueQTilde(double q, double muOverSigma) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "p_value_q_tilde", Native.D, 2, q, muOverSigma);
            return new PValueZ(out.getAtIndex(Native.D, 0), out.getAtIndex(Native.D, 1));
        }
    }

    /** Boundary-adjusted p-value and significance; out points to [p, z].
     * @param q q input; see the Java user page for its domain and units
     * @param muOverSigma muOverSigma input; see the Java user page for its domain and units
     * @return PValueZF32 result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static PValueZF32 pValueQTilde(float q, float muOverSigma) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "p_value_q_tilde_f32", Native.F, 2, q, muOverSigma);
            return new PValueZF32(out.getAtIndex(Native.F, 0), out.getAtIndex(Native.F, 1));
        }
    }

    /** Asymptotic CLs ratio.
     * @param q q input; see the Java user page for its domain and units
     * @param qAsimov qAsimov input; see the Java user page for its domain and units
     * @return double result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static double clsFromQ(double q, double qAsimov) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "cls_from_q", Native.D, 1, q, qAsimov);
            return out.getAtIndex(Native.D, 0);
        }
    }

    /** Asymptotic CLs ratio.
     * @param q q input; see the Java user page for its domain and units
     * @param qAsimov qAsimov input; see the Java user page for its domain and units
     * @return float result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static float clsFromQ(float q, float qAsimov) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "cls_from_q_f32", Native.F, 1, q, qAsimov);
            return out.getAtIndex(Native.F, 0);
        }
    }

    /** Expected asymptotic CLs upper limit.
     * @param sigma sigma input; see the Java user page for its domain and units
     * @param cl cl input; see the Java user page for its domain and units
     * @param nSigma nSigma input; see the Java user page for its domain and units
     * @return double result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static double expectedClsLimit(double sigma, double cl, double nSigma) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "expected_cls_limit", Native.D, 1, sigma, cl, nSigma);
            return out.getAtIndex(Native.D, 0);
        }
    }

    /** Expected asymptotic CLs upper limit.
     * @param sigma sigma input; see the Java user page for its domain and units
     * @param cl cl input; see the Java user page for its domain and units
     * @param nSigma nSigma input; see the Java user page for its domain and units
     * @return float result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static float expectedClsLimit(float sigma, float cl, float nSigma) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "expected_cls_limit_f32", Native.F, 1, sigma, cl, nSigma);
            return out.getAtIndex(Native.F, 0);
        }
    }

    /** Gross-Vitells global p-value bound.
     * @param q q input; see the Java user page for its domain and units
     * @param nRef nRef input; see the Java user page for its domain and units
     * @param qRef qRef input; see the Java user page for its domain and units
     * @return double result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static double grossVitellsPGlobal(double q, double nRef, double qRef) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "gross_vitells_p_global", Native.D, 1, q, nRef, qRef);
            return out.getAtIndex(Native.D, 0);
        }
    }

    /** Gross-Vitells global p-value bound.
     * @param q q input; see the Java user page for its domain and units
     * @param nRef nRef input; see the Java user page for its domain and units
     * @param qRef qRef input; see the Java user page for its domain and units
     * @return float result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static float grossVitellsPGlobal(float q, float nRef, float qRef) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "gross_vitells_p_global_f32", Native.F, 1, q, nRef, qRef);
            return out.getAtIndex(Native.F, 0);
        }
    }

    /** Gross-Vitells trials factor.
     * @param q q input; see the Java user page for its domain and units
     * @param nRef nRef input; see the Java user page for its domain and units
     * @param qRef qRef input; see the Java user page for its domain and units
     * @return double result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static double trialsFactor(double q, double nRef, double qRef) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "trials_factor", Native.D, 1, q, nRef, qRef);
            return out.getAtIndex(Native.D, 0);
        }
    }

    /** Gross-Vitells trials factor.
     * @param q q input; see the Java user page for its domain and units
     * @param nRef nRef input; see the Java user page for its domain and units
     * @param qRef qRef input; see the Java user page for its domain and units
     * @return float result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static float trialsFactor(float q, float nRef, float qRef) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "trials_factor_f32", Native.F, 1, q, nRef, qRef);
            return out.getAtIndex(Native.F, 0);
        }
    }

    /** Sidak global p-value.
     * @param pLocal pLocal input; see the Java user page for its domain and units
     * @param trials trials input; see the Java user page for its domain and units
     * @return double result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static double sidakPGlobal(double pLocal, double trials) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "sidak_p_global", Native.D, 1, pLocal, trials);
            return out.getAtIndex(Native.D, 0);
        }
    }

    /** Sidak global p-value.
     * @param pLocal pLocal input; see the Java user page for its domain and units
     * @param trials trials input; see the Java user page for its domain and units
     * @return float result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static float sidakPGlobal(float pLocal, float trials) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "sidak_p_global_f32", Native.F, 1, pLocal, trials);
            return out.getAtIndex(Native.F, 0);
        }
    }

    /** Signed Li-Ma on/off significance.
     * @param nOn nOn input; see the Java user page for its domain and units
     * @param nOff nOff input; see the Java user page for its domain and units
     * @param alpha alpha input; see the Java user page for its domain and units
     * @return double result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static double liMaZ(int nOn, int nOff, double alpha) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "li_ma_z", Native.D, 1, nOn, nOff, alpha);
            return out.getAtIndex(Native.D, 0);
        }
    }

    /** Signed Li-Ma on/off significance.
     * @param nOn nOn input; see the Java user page for its domain and units
     * @param nOff nOff input; see the Java user page for its domain and units
     * @param alpha alpha input; see the Java user page for its domain and units
     * @return float result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static float liMaZ(int nOn, int nOff, float alpha) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "li_ma_z_f32", Native.F, 1, nOn, nOff, alpha);
            return out.getAtIndex(Native.F, 0);
        }
    }

    /** Profiled background of the on/off model.
     * @param nOn nOn input; see the Java user page for its domain and units
     * @param nOff nOff input; see the Java user page for its domain and units
     * @param tau tau input; see the Java user page for its domain and units
     * @param s s input; see the Java user page for its domain and units
     * @return double result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static double onoffProfileB(int nOn, int nOff, double tau, double s) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "onoff_profile_b", Native.D, 1, nOn, nOff, tau, s);
            return out.getAtIndex(Native.D, 0);
        }
    }

    /** Profiled background of the on/off model.
     * @param nOn nOn input; see the Java user page for its domain and units
     * @param nOff nOff input; see the Java user page for its domain and units
     * @param tau tau input; see the Java user page for its domain and units
     * @param s s input; see the Java user page for its domain and units
     * @return float result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static float onoffProfileB(int nOn, int nOff, float tau, float s) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "onoff_profile_b_f32", Native.F, 1, nOn, nOff, tau, s);
            return out.getAtIndex(Native.F, 0);
        }
    }

    /** On/off profile likelihood-ratio statistic.
     * @param nOn nOn input; see the Java user page for its domain and units
     * @param nOff nOff input; see the Java user page for its domain and units
     * @param tau tau input; see the Java user page for its domain and units
     * @param s s input; see the Java user page for its domain and units
     * @return double result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static double onoffQ(int nOn, int nOff, double tau, double s) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "onoff_q", Native.D, 1, nOn, nOff, tau, s);
            return out.getAtIndex(Native.D, 0);
        }
    }

    /** On/off profile likelihood-ratio statistic.
     * @param nOn nOn input; see the Java user page for its domain and units
     * @param nOff nOff input; see the Java user page for its domain and units
     * @param tau tau input; see the Java user page for its domain and units
     * @param s s input; see the Java user page for its domain and units
     * @return float result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static float onoffQ(int nOn, int nOff, float tau, float s) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "onoff_q_f32", Native.F, 1, nOn, nOff, tau, s);
            return out.getAtIndex(Native.F, 0);
        }
    }

    /** Poisson probability mass.
     * @param n n input; see the Java user page for its domain and units
     * @param mu mu input; see the Java user page for its domain and units
     * @return double result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static double poissonPmf(int n, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "poisson_pmf", Native.D, 1, n, mu);
            return out.getAtIndex(Native.D, 0);
        }
    }

    /** Poisson probability mass.
     * @param n n input; see the Java user page for its domain and units
     * @param mu mu input; see the Java user page for its domain and units
     * @return float result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static float poissonPmf(int n, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "poisson_pmf_f32", Native.F, 1, n, mu);
            return out.getAtIndex(Native.F, 0);
        }
    }

    /** Poisson distribution function.
     * @param n n input; see the Java user page for its domain and units
     * @param mu mu input; see the Java user page for its domain and units
     * @return double result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static double poissonCdf(int n, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "poisson_cdf", Native.D, 1, n, mu);
            return out.getAtIndex(Native.D, 0);
        }
    }

    /** Poisson distribution function.
     * @param n n input; see the Java user page for its domain and units
     * @param mu mu input; see the Java user page for its domain and units
     * @return float result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static float poissonCdf(int n, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "poisson_cdf_f32", Native.F, 1, n, mu);
            return out.getAtIndex(Native.F, 0);
        }
    }

    /** Poisson upper tail above n.
     * @param n n input; see the Java user page for its domain and units
     * @param mu mu input; see the Java user page for its domain and units
     * @return double result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static double poissonSf(int n, double mu) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "poisson_sf", Native.D, 1, n, mu);
            return out.getAtIndex(Native.D, 0);
        }
    }

    /** Poisson upper tail above n.
     * @param n n input; see the Java user page for its domain and units
     * @param mu mu input; see the Java user page for its domain and units
     * @return float result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static float poissonSf(int n, float mu) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "poisson_sf_f32", Native.F, 1, n, mu);
            return out.getAtIndex(Native.F, 0);
        }
    }

    /** CLs values; out points to three values.
     * @param n n input; see the Java user page for its domain and units
     * @param s s input; see the Java user page for its domain and units
     * @param b b input; see the Java user page for its domain and units
     * @return ClsValues result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static ClsValues clsValues(int n, double s, double b) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "cls_values", Native.D, 3, n, s, b);
            return new ClsValues(out.getAtIndex(Native.D, 0), out.getAtIndex(Native.D, 1), out.getAtIndex(Native.D, 2));
        }
    }

    /** CLs values; out points to three values.
     * @param n n input; see the Java user page for its domain and units
     * @param s s input; see the Java user page for its domain and units
     * @param b b input; see the Java user page for its domain and units
     * @return ClsValuesF32 result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static ClsValuesF32 clsValues(int n, float s, float b) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "cls_values_f32", Native.F, 3, n, s, b);
            return new ClsValuesF32(out.getAtIndex(Native.F, 0), out.getAtIndex(Native.F, 1), out.getAtIndex(Native.F, 2));
        }
    }

    /** CLs upper limit on the signal.
     * @param n n input; see the Java user page for its domain and units
     * @param b b input; see the Java user page for its domain and units
     * @param cl cl input; see the Java user page for its domain and units
     * @return double result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static double clsUpperLimit(int n, double b, double cl) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "cls_upper_limit", Native.D, 1, n, b, cl);
            return out.getAtIndex(Native.D, 0);
        }
    }

    /** CLs upper limit on the signal.
     * @param n n input; see the Java user page for its domain and units
     * @param b b input; see the Java user page for its domain and units
     * @param cl cl input; see the Java user page for its domain and units
     * @return float result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static float clsUpperLimit(int n, float b, float cl) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "cls_upper_limit_f32", Native.F, 1, n, b, cl);
            return out.getAtIndex(Native.F, 0);
        }
    }

    /** Expected CLs limits; out points to five values.
     * @param b b input; see the Java user page for its domain and units
     * @param cl cl input; see the Java user page for its domain and units
     * @return ExpectedLimits result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static ExpectedLimits clsExpectedLimits(double b, double cl) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "cls_expected_limits", Native.D, 5, b, cl);
            return new ExpectedLimits(out.getAtIndex(Native.D, 0), out.getAtIndex(Native.D, 1), out.getAtIndex(Native.D, 2), out.getAtIndex(Native.D, 3), out.getAtIndex(Native.D, 4));
        }
    }

    /** Expected CLs limits; out points to five values.
     * @param b b input; see the Java user page for its domain and units
     * @param cl cl input; see the Java user page for its domain and units
     * @return ExpectedLimitsF32 result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static ExpectedLimitsF32 clsExpectedLimits(float b, float cl) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "cls_expected_limits_f32", Native.F, 5, b, cl);
            return new ExpectedLimitsF32(out.getAtIndex(Native.F, 0), out.getAtIndex(Native.F, 1), out.getAtIndex(Native.F, 2), out.getAtIndex(Native.F, 3), out.getAtIndex(Native.F, 4));
        }
    }

    /** Counting discovery p-value and significance; out points to [p, z].
     * @param n n input; see the Java user page for its domain and units
     * @param b b input; see the Java user page for its domain and units
     * @return PValueZ result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static PValueZ discoveryPValue(int n, double b) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "discovery_p_value", Native.D, 2, n, b);
            return new PValueZ(out.getAtIndex(Native.D, 0), out.getAtIndex(Native.D, 1));
        }
    }

    /** Counting discovery p-value and significance; out points to [p, z].
     * @param n n input; see the Java user page for its domain and units
     * @param b b input; see the Java user page for its domain and units
     * @return PValueZF32 result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static PValueZF32 discoveryPValue(int n, float b) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "discovery_p_value_f32", Native.F, 2, n, b);
            return new PValueZF32(out.getAtIndex(Native.F, 0), out.getAtIndex(Native.F, 1));
        }
    }

    /** Likelihood-ratio discovery significance.
     * @param n n input; see the Java user page for its domain and units
     * @param b b input; see the Java user page for its domain and units
     * @return double result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static double lrDiscoveryZ(int n, double b) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "lr_discovery_z", Native.D, 1, n, b);
            return out.getAtIndex(Native.D, 0);
        }
    }

    /** Likelihood-ratio discovery significance.
     * @param n n input; see the Java user page for its domain and units
     * @param b b input; see the Java user page for its domain and units
     * @return float result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static float lrDiscoveryZ(int n, float b) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "lr_discovery_z_f32", Native.F, 1, n, b);
            return out.getAtIndex(Native.F, 0);
        }
    }

    /** Smallest count that reaches the significance; out is a u32.
     * @param b b input; see the Java user page for its domain and units
     * @param z z input; see the Java user page for its domain and units
     * @return int result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static int discoveryCount(double b, double z) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "discovery_count", Native.I, 1, b, z);
            return out.getAtIndex(Native.I, 0);
        }
    }

    /** Smallest count that reaches the significance; out is a u32.
     * @param b b input; see the Java user page for its domain and units
     * @param z z input; see the Java user page for its domain and units
     * @return int result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static int discoveryCount(float b, float z) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "discovery_count_f32", Native.I, 1, b, z);
            return out.getAtIndex(Native.I, 0);
        }
    }

    /** Feldman-Cousins acceptance region; out points to two counts.
     * @param mu mu input; see the Java user page for its domain and units
     * @param b b input; see the Java user page for its domain and units
     * @param cl cl input; see the Java user page for its domain and units
     * @return CountInterval result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static CountInterval fcAcceptance(double mu, double b, double cl) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "fc_acceptance", Native.I, 2, mu, b, cl);
            return new CountInterval(out.getAtIndex(Native.I, 0), out.getAtIndex(Native.I, 1));
        }
    }

    /** Feldman-Cousins acceptance region; out points to two counts.
     * @param mu mu input; see the Java user page for its domain and units
     * @param b b input; see the Java user page for its domain and units
     * @param cl cl input; see the Java user page for its domain and units
     * @return CountInterval result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static CountInterval fcAcceptance(float mu, float b, float cl) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "fc_acceptance_f32", Native.I, 2, mu, b, cl);
            return new CountInterval(out.getAtIndex(Native.I, 0), out.getAtIndex(Native.I, 1));
        }
    }

    /** Feldman-Cousins interval; out points to two values.
     * @param n n input; see the Java user page for its domain and units
     * @param b b input; see the Java user page for its domain and units
     * @param cl cl input; see the Java user page for its domain and units
     * @param step step input; see the Java user page for its domain and units
     * @param muMax muMax input; see the Java user page for its domain and units
     * @return Interval result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static Interval fcInterval(int n, double b, double cl, double step, double muMax) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "fc_interval", Native.D, 2, n, b, cl, step, muMax);
            return new Interval(out.getAtIndex(Native.D, 0), out.getAtIndex(Native.D, 1));
        }
    }

    /** Feldman-Cousins interval; out points to two values.
     * @param n n input; see the Java user page for its domain and units
     * @param b b input; see the Java user page for its domain and units
     * @param cl cl input; see the Java user page for its domain and units
     * @param step step input; see the Java user page for its domain and units
     * @param muMax muMax input; see the Java user page for its domain and units
     * @return IntervalF32 result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static IntervalF32 fcInterval(int n, float b, float cl, float step, float muMax) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "fc_interval_f32", Native.F, 2, n, b, cl, step, muMax);
            return new IntervalF32(out.getAtIndex(Native.F, 0), out.getAtIndex(Native.F, 1));
        }
    }

    /** Limits of the ratio of two counts. The upper limit may be absent: the native call then gives NaN with status absent_limit and Java throws.
     * @param a first count
     * @param b second count
     * @param exposureA exposure of the first count
     * @param exposureB exposure of the second count
     * @param cl confidence level
     * @param method 0 exact, 1 wilson, 2 bayes
     * @param priorA prior for the first count
     * @param priorB prior for the second count
     * @return Interval result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static Interval countRatioInterval(int a, int b, double exposureA, double exposureB, double cl, int method, double priorA, double priorB) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "count_ratio_interval", Native.D, 2, a, b, exposureA, exposureB, cl, method, priorA, priorB);
            return new Interval(out.getAtIndex(Native.D, 0), out.getAtIndex(Native.D, 1));
        }
    }

    /** Limits of the ratio of two counts. The upper limit may be absent: the native call then gives NaN with status absent_limit and Java throws.
     * @param a first count
     * @param b second count
     * @param exposureA exposure of the first count
     * @param exposureB exposure of the second count
     * @param cl confidence level
     * @param method 0 exact, 1 wilson, 2 bayes
     * @param priorA prior for the first count
     * @param priorB prior for the second count
     * @return IntervalF32 result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static IntervalF32 countRatioInterval(int a, int b, float exposureA, float exposureB, float cl, int method, float priorA, float priorB) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "count_ratio_interval_f32", Native.F, 2, a, b, exposureA, exposureB, cl, method, priorA, priorB);
            return new IntervalF32(out.getAtIndex(Native.F, 0), out.getAtIndex(Native.F, 1));
        }
    }

    /** Limits of the hardness ratio, inside [-1, 1]. No limit is absent.
     * @param hard first count
     * @param soft second count
     * @param exposureHard exposure of the first count
     * @param exposureSoft exposure of the second count
     * @param cl confidence level
     * @param method 0 exact, 1 wilson, 2 bayes
     * @param priorA prior for the first count
     * @param priorB prior for the second count
     * @return Interval result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static Interval hardnessRatioInterval(int hard, int soft, double exposureHard, double exposureSoft, double cl, int method, double priorA, double priorB) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "hardness_ratio_interval", Native.D, 2, hard, soft, exposureHard, exposureSoft, cl, method, priorA, priorB);
            return new Interval(out.getAtIndex(Native.D, 0), out.getAtIndex(Native.D, 1));
        }
    }

    /** Limits of the hardness ratio, inside [-1, 1]. No limit is absent.
     * @param hard first count
     * @param soft second count
     * @param exposureHard exposure of the first count
     * @param exposureSoft exposure of the second count
     * @param cl confidence level
     * @param method 0 exact, 1 wilson, 2 bayes
     * @param priorA prior for the first count
     * @param priorB prior for the second count
     * @return IntervalF32 result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static IntervalF32 hardnessRatioInterval(int hard, int soft, float exposureHard, float exposureSoft, float cl, int method, float priorA, float priorB) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "hardness_ratio_interval_f32", Native.F, 2, hard, soft, exposureHard, exposureSoft, cl, method, priorA, priorB);
            return new IntervalF32(out.getAtIndex(Native.F, 0), out.getAtIndex(Native.F, 1));
        }
    }

    /** Classical Poisson upper limit.
     * @param n n input; see the Java user page for its domain and units
     * @param cl cl input; see the Java user page for its domain and units
     * @return double result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static double upperLimit(int n, double cl) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "upper_limit", Native.D, 1, n, cl);
            return out.getAtIndex(Native.D, 0);
        }
    }

    /** Classical Poisson upper limit.
     * @param n n input; see the Java user page for its domain and units
     * @param cl cl input; see the Java user page for its domain and units
     * @return float result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static float upperLimit(int n, float cl) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "upper_limit_f32", Native.F, 1, n, cl);
            return out.getAtIndex(Native.F, 0);
        }
    }

    /** Classical Poisson lower limit.
     * @param n n input; see the Java user page for its domain and units
     * @param cl cl input; see the Java user page for its domain and units
     * @return double result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static double lowerLimit(int n, double cl) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "lower_limit", Native.D, 1, n, cl);
            return out.getAtIndex(Native.D, 0);
        }
    }

    /** Classical Poisson lower limit.
     * @param n n input; see the Java user page for its domain and units
     * @param cl cl input; see the Java user page for its domain and units
     * @return float result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static float lowerLimit(int n, float cl) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "lower_limit_f32", Native.F, 1, n, cl);
            return out.getAtIndex(Native.F, 0);
        }
    }

    /** Central Poisson interval; out points to two values.
     * @param n n input; see the Java user page for its domain and units
     * @param cl cl input; see the Java user page for its domain and units
     * @return Interval result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static Interval centralInterval(int n, double cl) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "central_interval", Native.D, 2, n, cl);
            return new Interval(out.getAtIndex(Native.D, 0), out.getAtIndex(Native.D, 1));
        }
    }

    /** Central Poisson interval; out points to two values.
     * @param n n input; see the Java user page for its domain and units
     * @param cl cl input; see the Java user page for its domain and units
     * @return IntervalF32 result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static IntervalF32 centralInterval(int n, float cl) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "central_interval_f32", Native.F, 2, n, cl);
            return new IntervalF32(out.getAtIndex(Native.F, 0), out.getAtIndex(Native.F, 1));
        }
    }

    /** Regularized incomplete beta function.
     * @param x the point, 0 to 1
     * @param a the first shape, above 0
     * @param b the second shape, above 0
     * @return the value of the function, 0 to 1
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static double betaCdf(double x, double a, double b) {
        return real("beta_cdf", x, a, b);
    }

    /** Regularized incomplete beta function, single precision.
     * @param x the point, 0 to 1
     * @param a the first shape, above 0
     * @param b the second shape, above 0
     * @return the value of the function, 0 to 1
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static float betaCdf(float x, float a, float b) {
        return realF32("beta_cdf_f32", x, a, b);
    }

    /** Beta quantile, the inverse of betaCdf.
     * @param p the probability, 0 to 1
     * @param a the first shape, above 0
     * @param b the second shape, above 0
     * @return the point x with betaCdf(x, a, b) equal to p
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static double betaQuantile(double p, double a, double b) {
        return real("beta_quantile", p, a, b);
    }

    /** Beta quantile, single precision.
     * @param p the probability, 0 to 1
     * @param a the first shape, above 0
     * @param b the second shape, above 0
     * @return the point x with betaCdf(x, a, b) equal to p
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static float betaQuantile(float p, float a, float b) {
        return realF32("beta_quantile_f32", p, a, b);
    }

    /** Bayesian credible interval of the fraction k/n.
     * @param k the number of successes, 0 to n
     * @param n the number of trials
     * @param cl the credible level, above 0 and below 1
     * @param priorA the first shape of the beta prior, above 0 (1 for a uniform prior)
     * @param priorB the second shape of the beta prior, above 0 (1 for a uniform prior)
     * @return the lower and upper end of the interval
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static Interval fractionIntervalBayes(int k, int n, double cl, double priorA, double priorB) {
        return pair("fraction_interval_bayes", k, n, cl, priorA, priorB);
    }

    /** Bayesian credible interval of the fraction k/n, single precision.
     * @param k the number of successes, 0 to n
     * @param n the number of trials
     * @param cl the credible level, above 0 and below 1
     * @param priorA the first shape of the beta prior, above 0 (1 for a uniform prior)
     * @param priorB the second shape of the beta prior, above 0 (1 for a uniform prior)
     * @return the lower and upper end of the interval
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static IntervalF32 fractionIntervalBayes(int k, int n, float cl, float priorA, float priorB) {
        return pairF32("fraction_interval_bayes_f32", k, n, cl, priorA, priorB);
    }

    /** Median of the Bayesian posterior of the fraction k/n.
     * @param k the number of successes, 0 to n
     * @param n the number of trials
     * @param priorA the first shape of the beta prior, above 0 (1 for a uniform prior)
     * @param priorB the second shape of the beta prior, above 0 (1 for a uniform prior)
     * @return the median of the fraction
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static double fractionMedianBayes(int k, int n, double priorA, double priorB) {
        return real("fraction_median_bayes", k, n, priorA, priorB);
    }

    /** Median of the Bayesian posterior of the fraction k/n, single precision.
     * @param k the number of successes, 0 to n
     * @param n the number of trials
     * @param priorA the first shape of the beta prior, above 0 (1 for a uniform prior)
     * @param priorB the second shape of the beta prior, above 0 (1 for a uniform prior)
     * @return the median of the fraction
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static float fractionMedianBayes(int k, int n, float priorA, float priorB) {
        return realF32("fraction_median_bayes_f32", k, n, priorA, priorB);
    }

    /** Exact (Clopper-Pearson) interval of the fraction k/n.
     * @param k the number of successes, 0 to n
     * @param n the number of trials
     * @param cl the confidence level, above 0 and below 1
     * @return the lower and upper end of the interval
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static Interval fractionIntervalExact(int k, int n, double cl) {
        return pair("fraction_interval_exact", k, n, cl);
    }

    /** Exact (Clopper-Pearson) interval of the fraction k/n, single precision.
     * @param k the number of successes, 0 to n
     * @param n the number of trials
     * @param cl the confidence level, above 0 and below 1
     * @return the lower and upper end of the interval
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static IntervalF32 fractionIntervalExact(int k, int n, float cl) {
        return pairF32("fraction_interval_exact_f32", k, n, cl);
    }

    /** Wilson score interval of the fraction k/n.
     * @param k the number of successes, 0 to n
     * @param n the number of trials
     * @param cl the confidence level, above 0 and below 1
     * @return the lower and upper end of the interval
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static Interval fractionIntervalWilson(int k, int n, double cl) {
        return pair("fraction_interval_wilson", k, n, cl);
    }

    /** Wilson score interval of the fraction k/n, single precision.
     * @param k the number of successes, 0 to n
     * @param n the number of trials
     * @param cl the confidence level, above 0 and below 1
     * @return the lower and upper end of the interval
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static IntervalF32 fractionIntervalWilson(int k, int n, float cl) {
        return pairF32("fraction_interval_wilson_f32", k, n, cl);
    }

    /** Cash statistic of counts against a model.
     * @param counts the counts of the bins
     * @param model the expected counts of the bins, above 0, as many as the counts
     * @return the Cash statistic
     * @throws PhysStatsException if the native library rejects the input or has no result
     * @throws IllegalArgumentException if the arrays have different lengths
     */
    public static double cash(int[] counts, double[] model) {
        sameLength(counts.length, model.length);
        return real("cash", counts, model, (long) counts.length);
    }

    /** Cash statistic of counts against a model, single precision.
     * @param counts the counts of the bins
     * @param model the expected counts of the bins, above 0, as many as the counts
     * @return the Cash statistic
     * @throws PhysStatsException if the native library rejects the input or has no result
     * @throws IllegalArgumentException if the arrays have different lengths
     */
    public static float cash(int[] counts, float[] model) {
        sameLength(counts.length, model.length);
        return realF32("cash_f32", counts, model, (long) counts.length);
    }

    /** C statistic (Cash minus the saturated term) of counts against a model.
     * @param counts the counts of the bins
     * @param model the expected counts of the bins, above 0, as many as the counts
     * @return the C statistic
     * @throws PhysStatsException if the native library rejects the input or has no result
     * @throws IllegalArgumentException if the arrays have different lengths
     */
    public static double cstat(int[] counts, double[] model) {
        sameLength(counts.length, model.length);
        return real("cstat", counts, model, (long) counts.length);
    }

    /** C statistic of counts against a model, single precision.
     * @param counts the counts of the bins
     * @param model the expected counts of the bins, above 0, as many as the counts
     * @return the C statistic
     * @throws PhysStatsException if the native library rejects the input or has no result
     * @throws IllegalArgumentException if the arrays have different lengths
     */
    public static float cstat(int[] counts, float[] model) {
        sameLength(counts.length, model.length);
        return realF32("cstat_f32", counts, model, (long) counts.length);
    }

    /** Expected value and standard deviation of the C statistic.
     * @param model the expected counts of the bins, above 0
     * @return the expected value as lower and the standard deviation as upper
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static Interval cstatExpected(double[] model) {
        return pair("cstat_expected", model, (long) model.length);
    }

    /** Expected value and standard deviation of the C statistic, single precision.
     * @param model the expected counts of the bins, above 0
     * @return the expected value as lower and the standard deviation as upper
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static IntervalF32 cstatExpected(float[] model) {
        return pairF32("cstat_expected_f32", model, (long) model.length);
    }

    /** W statistic of on and off counts.
     * @param onCounts the counts in the on region
     * @param offCounts the counts in the off region, as many as the on counts
     * @param modelSignal the expected signal of the bins, as many as the on counts
     * @param tau the ratio of the off exposure to the on exposure, above 0
     * @return the W statistic
     * @throws PhysStatsException if the native library rejects the input or has no result
     * @throws IllegalArgumentException if the arrays have different lengths
     */
    public static double wstat(int[] onCounts, int[] offCounts, double[] modelSignal, double tau) {
        sameLength(onCounts.length, offCounts.length);
        sameLength(onCounts.length, modelSignal.length);
        return real("wstat", onCounts, offCounts, modelSignal, (long) onCounts.length, tau);
    }

    /** W statistic of on and off counts, single precision.
     * @param onCounts the counts in the on region
     * @param offCounts the counts in the off region, as many as the on counts
     * @param modelSignal the expected signal of the bins, as many as the on counts
     * @param tau the ratio of the off exposure to the on exposure, above 0
     * @return the W statistic
     * @throws PhysStatsException if the native library rejects the input or has no result
     * @throws IllegalArgumentException if the arrays have different lengths
     */
    public static float wstat(int[] onCounts, int[] offCounts, float[] modelSignal, float tau) {
        sameLength(onCounts.length, offCounts.length);
        sameLength(onCounts.length, modelSignal.length);
        return realF32("wstat_f32", onCounts, offCounts, modelSignal, (long) onCounts.length, tau);
    }

    /** Binomial on/off p-value.
     * @param nOn nOn input; see the Java user page for its domain and units
     * @param nOff nOff input; see the Java user page for its domain and units
     * @param tau tau input; see the Java user page for its domain and units
     * @return double result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static double onoffPBi(int nOn, int nOff, double tau) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "onoff_p_bi", Native.D, 1, nOn, nOff, tau);
            return out.getAtIndex(Native.D, 0);
        }
    }

    /** Binomial on/off p-value.
     * @param nOn nOn input; see the Java user page for its domain and units
     * @param nOff nOff input; see the Java user page for its domain and units
     * @param tau tau input; see the Java user page for its domain and units
     * @return float result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static float onoffPBi(int nOn, int nOff, float tau) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "onoff_p_bi_f32", Native.F, 1, nOn, nOff, tau);
            return out.getAtIndex(Native.F, 0);
        }
    }

    /** Binomial on/off significance.
     * @param nOn nOn input; see the Java user page for its domain and units
     * @param nOff nOff input; see the Java user page for its domain and units
     * @param tau tau input; see the Java user page for its domain and units
     * @return double result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static double onoffZBi(int nOn, int nOff, double tau) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "onoff_z_bi", Native.D, 1, nOn, nOff, tau);
            return out.getAtIndex(Native.D, 0);
        }
    }

    /** Binomial on/off significance.
     * @param nOn nOn input; see the Java user page for its domain and units
     * @param nOff nOff input; see the Java user page for its domain and units
     * @param tau tau input; see the Java user page for its domain and units
     * @return float result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static float onoffZBi(int nOn, int nOff, float tau) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "onoff_z_bi_f32", Native.F, 1, nOn, nOff, tau);
            return out.getAtIndex(Native.F, 0);
        }
    }

    /** Gaussian Feldman-Cousins acceptance range, as two values.
     * @param m m input; see the Java user page for its domain and units
     * @param cl cl input; see the Java user page for its domain and units
     * @return Interval result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static Interval fcGaussAcceptance(double m, double cl) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "fc_gauss_acceptance", Native.D, 2, m, cl);
            return new Interval(out.getAtIndex(Native.D, 0), out.getAtIndex(Native.D, 1));
        }
    }

    /** Gaussian Feldman-Cousins acceptance range, as two values.
     * @param m m input; see the Java user page for its domain and units
     * @param cl cl input; see the Java user page for its domain and units
     * @return IntervalF32 result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static IntervalF32 fcGaussAcceptance(float m, float cl) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "fc_gauss_acceptance_f32", Native.F, 2, m, cl);
            return new IntervalF32(out.getAtIndex(Native.F, 0), out.getAtIndex(Native.F, 1));
        }
    }

    /** Gaussian Feldman-Cousins interval, as two values.
     * @param x x input; see the Java user page for its domain and units
     * @param cl cl input; see the Java user page for its domain and units
     * @return Interval result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static Interval fcGaussInterval(double x, double cl) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "fc_gauss_interval", Native.D, 2, x, cl);
            return new Interval(out.getAtIndex(Native.D, 0), out.getAtIndex(Native.D, 1));
        }
    }

    /** Gaussian Feldman-Cousins interval, as two values.
     * @param x x input; see the Java user page for its domain and units
     * @param cl cl input; see the Java user page for its domain and units
     * @return IntervalF32 result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static IntervalF32 fcGaussInterval(float x, float cl) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "fc_gauss_interval_f32", Native.F, 2, x, cl);
            return new IntervalF32(out.getAtIndex(Native.F, 0), out.getAtIndex(Native.F, 1));
        }
    }

    /** Gaussian Feldman-Cousins interval for a standard deviation, as two values.
     * @param x x input; see the Java user page for its domain and units
     * @param sigma sigma input; see the Java user page for its domain and units
     * @param cl cl input; see the Java user page for its domain and units
     * @return Interval result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static Interval fcGaussIntervalSigma(double x, double sigma, double cl) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "fc_gauss_interval_sigma", Native.D, 2, x, sigma, cl);
            return new Interval(out.getAtIndex(Native.D, 0), out.getAtIndex(Native.D, 1));
        }
    }

    /** Gaussian Feldman-Cousins interval for a standard deviation, as two values.
     * @param x x input; see the Java user page for its domain and units
     * @param sigma sigma input; see the Java user page for its domain and units
     * @param cl cl input; see the Java user page for its domain and units
     * @return IntervalF32 result
     * @throws PhysStatsException if the native library rejects the input or has no result
     */
    public static IntervalF32 fcGaussIntervalSigma(float x, float sigma, float cl) {
        try (Arena arena = Arena.ofConfined()) {
            var out = Native.call(arena, "fc_gauss_interval_sigma_f32", Native.F, 2, x, sigma, cl);
            return new IntervalF32(out.getAtIndex(Native.F, 0), out.getAtIndex(Native.F, 1));
        }
    }

    /** Propagate input uncertainty through asimovDiscoveryZ, independent inputs.
     * @param s the measured input; an exact number has standard deviation 0
     * @param b the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     */
    public static UncertainResult asimovDiscoveryZ(Measured s, Measured b) {
        return asimovDiscoveryZPropagate(new double[] {s.value(), b.value()}, new double[] {s.stdDev(), b.stdDev()}, null);
    }

    /** Propagate input uncertainty through asimovDiscoveryZ with arrays and a correlation matrix.
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     * @throws IllegalArgumentException when an array length does not match the real inputs
     */
    public static UncertainResult asimovDiscoveryZPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        var outputs = Uncertain.run("asimov_discovery_z", new int[] {},
            new String[] {"s", "b"},
            new String[] {"asimov_discovery_z"}, values, stdDevs, correlation);
        return outputs.get(0).get();
    }

    /** Propagate input uncertainty through asimovDiscoveryZUnc, independent inputs.
     * @param s the measured input; an exact number has standard deviation 0
     * @param b the measured input; an exact number has standard deviation 0
     * @param sigmaB the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     */
    public static UncertainResult asimovDiscoveryZUnc(Measured s, Measured b, Measured sigmaB) {
        return asimovDiscoveryZUncPropagate(new double[] {s.value(), b.value(), sigmaB.value()}, new double[] {s.stdDev(), b.stdDev(), sigmaB.stdDev()}, null);
    }

    /** Propagate input uncertainty through asimovDiscoveryZUnc with arrays and a correlation matrix.
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     * @throws IllegalArgumentException when an array length does not match the real inputs
     */
    public static UncertainResult asimovDiscoveryZUncPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        var outputs = Uncertain.run("asimov_discovery_z_unc", new int[] {},
            new String[] {"s", "b", "sigma_b"},
            new String[] {"asimov_discovery_z_unc"}, values, stdDevs, correlation);
        return outputs.get(0).get();
    }

    /** Propagate input uncertainty through asimovExclusionZ, independent inputs.
     * @param s the measured input; an exact number has standard deviation 0
     * @param b the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     */
    public static UncertainResult asimovExclusionZ(Measured s, Measured b) {
        return asimovExclusionZPropagate(new double[] {s.value(), b.value()}, new double[] {s.stdDev(), b.stdDev()}, null);
    }

    /** Propagate input uncertainty through asimovExclusionZ with arrays and a correlation matrix.
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     * @throws IllegalArgumentException when an array length does not match the real inputs
     */
    public static UncertainResult asimovExclusionZPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        var outputs = Uncertain.run("asimov_exclusion_z", new int[] {},
            new String[] {"s", "b"},
            new String[] {"asimov_exclusion_z"}, values, stdDevs, correlation);
        return outputs.get(0).get();
    }

    /** Propagate input uncertainty through normalSf, independent inputs.
     * @param z the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     */
    public static UncertainResult normalSf(Measured z) {
        return normalSfPropagate(new double[] {z.value()}, new double[] {z.stdDev()}, null);
    }

    /** Propagate input uncertainty through normalSf with arrays and a correlation matrix.
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     * @throws IllegalArgumentException when an array length does not match the real inputs
     */
    public static UncertainResult normalSfPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        var outputs = Uncertain.run("normal_sf", new int[] {},
            new String[] {"z"},
            new String[] {"normal_sf"}, values, stdDevs, correlation);
        return outputs.get(0).get();
    }

    /** Propagate input uncertainty through normalCdf, independent inputs.
     * @param z the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     */
    public static UncertainResult normalCdf(Measured z) {
        return normalCdfPropagate(new double[] {z.value()}, new double[] {z.stdDev()}, null);
    }

    /** Propagate input uncertainty through normalCdf with arrays and a correlation matrix.
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     * @throws IllegalArgumentException when an array length does not match the real inputs
     */
    public static UncertainResult normalCdfPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        var outputs = Uncertain.run("normal_cdf", new int[] {},
            new String[] {"z"},
            new String[] {"normal_cdf"}, values, stdDevs, correlation);
        return outputs.get(0).get();
    }

    /** Propagate input uncertainty through zFromP, independent inputs.
     * @param p the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     */
    public static UncertainResult zFromP(Measured p) {
        return zFromPPropagate(new double[] {p.value()}, new double[] {p.stdDev()}, null);
    }

    /** Propagate input uncertainty through zFromP with arrays and a correlation matrix.
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     * @throws IllegalArgumentException when an array length does not match the real inputs
     */
    public static UncertainResult zFromPPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        var outputs = Uncertain.run("z_from_p", new int[] {},
            new String[] {"p"},
            new String[] {"z_from_p"}, values, stdDevs, correlation);
        return outputs.get(0).get();
    }

    /** Propagate input uncertainty through clsFromQ, independent inputs.
     * @param q the measured input; an exact number has standard deviation 0
     * @param qAsimov the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     */
    public static UncertainResult clsFromQ(Measured q, Measured qAsimov) {
        return clsFromQPropagate(new double[] {q.value(), qAsimov.value()}, new double[] {q.stdDev(), qAsimov.stdDev()}, null);
    }

    /** Propagate input uncertainty through clsFromQ with arrays and a correlation matrix.
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     * @throws IllegalArgumentException when an array length does not match the real inputs
     */
    public static UncertainResult clsFromQPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        var outputs = Uncertain.run("cls_from_q", new int[] {},
            new String[] {"q", "q_asimov"},
            new String[] {"cls_from_q"}, values, stdDevs, correlation);
        return outputs.get(0).get();
    }

    /** Propagate input uncertainty through expectedClsLimit, independent inputs.
     * @param sigma the measured input; an exact number has standard deviation 0
     * @param cl the measured input; an exact number has standard deviation 0
     * @param nSigma the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     */
    public static UncertainResult expectedClsLimit(Measured sigma, Measured cl, Measured nSigma) {
        return expectedClsLimitPropagate(new double[] {sigma.value(), cl.value(), nSigma.value()}, new double[] {sigma.stdDev(), cl.stdDev(), nSigma.stdDev()}, null);
    }

    /** Propagate input uncertainty through expectedClsLimit with arrays and a correlation matrix.
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     * @throws IllegalArgumentException when an array length does not match the real inputs
     */
    public static UncertainResult expectedClsLimitPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        var outputs = Uncertain.run("expected_cls_limit", new int[] {},
            new String[] {"sigma", "cl", "n_sigma"},
            new String[] {"expected_cls_limit"}, values, stdDevs, correlation);
        return outputs.get(0).get();
    }

    /** Propagate input uncertainty through grossVitellsPGlobal, independent inputs.
     * @param q the measured input; an exact number has standard deviation 0
     * @param nRef the measured input; an exact number has standard deviation 0
     * @param qRef the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     */
    public static UncertainResult grossVitellsPGlobal(Measured q, Measured nRef, Measured qRef) {
        return grossVitellsPGlobalPropagate(new double[] {q.value(), nRef.value(), qRef.value()}, new double[] {q.stdDev(), nRef.stdDev(), qRef.stdDev()}, null);
    }

    /** Propagate input uncertainty through grossVitellsPGlobal with arrays and a correlation matrix.
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     * @throws IllegalArgumentException when an array length does not match the real inputs
     */
    public static UncertainResult grossVitellsPGlobalPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        var outputs = Uncertain.run("gross_vitells_p_global", new int[] {},
            new String[] {"q", "n_ref", "q_ref"},
            new String[] {"gross_vitells_p_global"}, values, stdDevs, correlation);
        return outputs.get(0).get();
    }

    /** Propagate input uncertainty through trialsFactor, independent inputs.
     * @param q the measured input; an exact number has standard deviation 0
     * @param nRef the measured input; an exact number has standard deviation 0
     * @param qRef the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     */
    public static UncertainResult trialsFactor(Measured q, Measured nRef, Measured qRef) {
        return trialsFactorPropagate(new double[] {q.value(), nRef.value(), qRef.value()}, new double[] {q.stdDev(), nRef.stdDev(), qRef.stdDev()}, null);
    }

    /** Propagate input uncertainty through trialsFactor with arrays and a correlation matrix.
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     * @throws IllegalArgumentException when an array length does not match the real inputs
     */
    public static UncertainResult trialsFactorPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        var outputs = Uncertain.run("trials_factor", new int[] {},
            new String[] {"q", "n_ref", "q_ref"},
            new String[] {"trials_factor"}, values, stdDevs, correlation);
        return outputs.get(0).get();
    }

    /** Propagate input uncertainty through sidakPGlobal, independent inputs.
     * @param pLocal the measured input; an exact number has standard deviation 0
     * @param trials the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     */
    public static UncertainResult sidakPGlobal(Measured pLocal, Measured trials) {
        return sidakPGlobalPropagate(new double[] {pLocal.value(), trials.value()}, new double[] {pLocal.stdDev(), trials.stdDev()}, null);
    }

    /** Propagate input uncertainty through sidakPGlobal with arrays and a correlation matrix.
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     * @throws IllegalArgumentException when an array length does not match the real inputs
     */
    public static UncertainResult sidakPGlobalPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        var outputs = Uncertain.run("sidak_p_global", new int[] {},
            new String[] {"p_local", "trials"},
            new String[] {"sidak_p_global"}, values, stdDevs, correlation);
        return outputs.get(0).get();
    }

    /** Propagate input uncertainty through liMaZ, independent inputs.
     * @param nOn the integer count, unchanged
     * @param nOff the integer count, unchanged
     * @param alpha the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     */
    public static UncertainResult liMaZ(int nOn, int nOff, Measured alpha) {
        return liMaZPropagate(nOn, nOff, new double[] {alpha.value()}, new double[] {alpha.stdDev()}, null);
    }

    /** Propagate input uncertainty through liMaZ with arrays and a correlation matrix.
     * @param nOn the integer count, unchanged
     * @param nOff the integer count, unchanged
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     * @throws IllegalArgumentException when an array length does not match the real inputs
     */
    public static UncertainResult liMaZPropagate(int nOn, int nOff, double[] values, double[] stdDevs, double[][] correlation) {
        var outputs = Uncertain.run("li_ma_z", new int[] {nOn, nOff},
            new String[] {"alpha"},
            new String[] {"li_ma_z"}, values, stdDevs, correlation);
        return outputs.get(0).get();
    }

    /** Propagate input uncertainty through onoffProfileB, independent inputs.
     * @param nOn the integer count, unchanged
     * @param nOff the integer count, unchanged
     * @param tau the measured input; an exact number has standard deviation 0
     * @param s the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     */
    public static UncertainResult onoffProfileB(int nOn, int nOff, Measured tau, Measured s) {
        return onoffProfileBPropagate(nOn, nOff, new double[] {tau.value(), s.value()}, new double[] {tau.stdDev(), s.stdDev()}, null);
    }

    /** Propagate input uncertainty through onoffProfileB with arrays and a correlation matrix.
     * @param nOn the integer count, unchanged
     * @param nOff the integer count, unchanged
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     * @throws IllegalArgumentException when an array length does not match the real inputs
     */
    public static UncertainResult onoffProfileBPropagate(int nOn, int nOff, double[] values, double[] stdDevs, double[][] correlation) {
        var outputs = Uncertain.run("onoff_profile_b", new int[] {nOn, nOff},
            new String[] {"tau", "s"},
            new String[] {"onoff_profile_b"}, values, stdDevs, correlation);
        return outputs.get(0).get();
    }

    /** Propagate input uncertainty through onoffQ, independent inputs.
     * @param nOn the integer count, unchanged
     * @param nOff the integer count, unchanged
     * @param tau the measured input; an exact number has standard deviation 0
     * @param s the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     */
    public static UncertainResult onoffQ(int nOn, int nOff, Measured tau, Measured s) {
        return onoffQPropagate(nOn, nOff, new double[] {tau.value(), s.value()}, new double[] {tau.stdDev(), s.stdDev()}, null);
    }

    /** Propagate input uncertainty through onoffQ with arrays and a correlation matrix.
     * @param nOn the integer count, unchanged
     * @param nOff the integer count, unchanged
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     * @throws IllegalArgumentException when an array length does not match the real inputs
     */
    public static UncertainResult onoffQPropagate(int nOn, int nOff, double[] values, double[] stdDevs, double[][] correlation) {
        var outputs = Uncertain.run("onoff_q", new int[] {nOn, nOff},
            new String[] {"tau", "s"},
            new String[] {"onoff_q"}, values, stdDevs, correlation);
        return outputs.get(0).get();
    }

    /** Propagate input uncertainty through poissonPmf, independent inputs.
     * @param n the integer count, unchanged
     * @param mu the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     */
    public static UncertainResult poissonPmf(int n, Measured mu) {
        return poissonPmfPropagate(n, new double[] {mu.value()}, new double[] {mu.stdDev()}, null);
    }

    /** Propagate input uncertainty through poissonPmf with arrays and a correlation matrix.
     * @param n the integer count, unchanged
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     * @throws IllegalArgumentException when an array length does not match the real inputs
     */
    public static UncertainResult poissonPmfPropagate(int n, double[] values, double[] stdDevs, double[][] correlation) {
        var outputs = Uncertain.run("poisson_pmf", new int[] {n},
            new String[] {"mu"},
            new String[] {"poisson_pmf"}, values, stdDevs, correlation);
        return outputs.get(0).get();
    }

    /** Propagate input uncertainty through poissonCdf, independent inputs.
     * @param n the integer count, unchanged
     * @param mu the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     */
    public static UncertainResult poissonCdf(int n, Measured mu) {
        return poissonCdfPropagate(n, new double[] {mu.value()}, new double[] {mu.stdDev()}, null);
    }

    /** Propagate input uncertainty through poissonCdf with arrays and a correlation matrix.
     * @param n the integer count, unchanged
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     * @throws IllegalArgumentException when an array length does not match the real inputs
     */
    public static UncertainResult poissonCdfPropagate(int n, double[] values, double[] stdDevs, double[][] correlation) {
        var outputs = Uncertain.run("poisson_cdf", new int[] {n},
            new String[] {"mu"},
            new String[] {"poisson_cdf"}, values, stdDevs, correlation);
        return outputs.get(0).get();
    }

    /** Propagate input uncertainty through poissonSf, independent inputs.
     * @param n the integer count, unchanged
     * @param mu the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     */
    public static UncertainResult poissonSf(int n, Measured mu) {
        return poissonSfPropagate(n, new double[] {mu.value()}, new double[] {mu.stdDev()}, null);
    }

    /** Propagate input uncertainty through poissonSf with arrays and a correlation matrix.
     * @param n the integer count, unchanged
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     * @throws IllegalArgumentException when an array length does not match the real inputs
     */
    public static UncertainResult poissonSfPropagate(int n, double[] values, double[] stdDevs, double[][] correlation) {
        var outputs = Uncertain.run("poisson_sf", new int[] {n},
            new String[] {"mu"},
            new String[] {"poisson_sf"}, values, stdDevs, correlation);
        return outputs.get(0).get();
    }

    /** Propagate input uncertainty through clsUpperLimit, independent inputs.
     * @param n the integer count, unchanged
     * @param b the measured input; an exact number has standard deviation 0
     * @param cl the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     */
    public static UncertainResult clsUpperLimit(int n, Measured b, Measured cl) {
        return clsUpperLimitPropagate(n, new double[] {b.value(), cl.value()}, new double[] {b.stdDev(), cl.stdDev()}, null);
    }

    /** Propagate input uncertainty through clsUpperLimit with arrays and a correlation matrix.
     * @param n the integer count, unchanged
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     * @throws IllegalArgumentException when an array length does not match the real inputs
     */
    public static UncertainResult clsUpperLimitPropagate(int n, double[] values, double[] stdDevs, double[][] correlation) {
        var outputs = Uncertain.run("cls_upper_limit", new int[] {n},
            new String[] {"b", "cl"},
            new String[] {"cls_upper_limit"}, values, stdDevs, correlation);
        return outputs.get(0).get();
    }

    /** Propagate input uncertainty through lrDiscoveryZ, independent inputs.
     * @param n the integer count, unchanged
     * @param b the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     */
    public static UncertainResult lrDiscoveryZ(int n, Measured b) {
        return lrDiscoveryZPropagate(n, new double[] {b.value()}, new double[] {b.stdDev()}, null);
    }

    /** Propagate input uncertainty through lrDiscoveryZ with arrays and a correlation matrix.
     * @param n the integer count, unchanged
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     * @throws IllegalArgumentException when an array length does not match the real inputs
     */
    public static UncertainResult lrDiscoveryZPropagate(int n, double[] values, double[] stdDevs, double[][] correlation) {
        var outputs = Uncertain.run("lr_discovery_z", new int[] {n},
            new String[] {"b"},
            new String[] {"lr_discovery_z"}, values, stdDevs, correlation);
        return outputs.get(0).get();
    }

    /** Propagate input uncertainty through upperLimit, independent inputs.
     * @param n the integer count, unchanged
     * @param cl the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     */
    public static UncertainResult upperLimit(int n, Measured cl) {
        return upperLimitPropagate(n, new double[] {cl.value()}, new double[] {cl.stdDev()}, null);
    }

    /** Propagate input uncertainty through upperLimit with arrays and a correlation matrix.
     * @param n the integer count, unchanged
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     * @throws IllegalArgumentException when an array length does not match the real inputs
     */
    public static UncertainResult upperLimitPropagate(int n, double[] values, double[] stdDevs, double[][] correlation) {
        var outputs = Uncertain.run("upper_limit", new int[] {n},
            new String[] {"cl"},
            new String[] {"upper_limit"}, values, stdDevs, correlation);
        return outputs.get(0).get();
    }

    /** Propagate input uncertainty through lowerLimit, independent inputs.
     * @param n the integer count, unchanged
     * @param cl the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     */
    public static UncertainResult lowerLimit(int n, Measured cl) {
        return lowerLimitPropagate(n, new double[] {cl.value()}, new double[] {cl.stdDev()}, null);
    }

    /** Propagate input uncertainty through lowerLimit with arrays and a correlation matrix.
     * @param n the integer count, unchanged
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     * @throws IllegalArgumentException when an array length does not match the real inputs
     */
    public static UncertainResult lowerLimitPropagate(int n, double[] values, double[] stdDevs, double[][] correlation) {
        var outputs = Uncertain.run("lower_limit", new int[] {n},
            new String[] {"cl"},
            new String[] {"lower_limit"}, values, stdDevs, correlation);
        return outputs.get(0).get();
    }

    /** Propagate input uncertainty through pValueFromQ, independent inputs.
     * @param q the measured input; an exact number has standard deviation 0
     * @return one output per component, in the plain result order; an output may be unavailable
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     */
    public static List<UncertainOutput> pValueFromQ(Measured q) {
        return pValueFromQPropagate(new double[] {q.value()}, new double[] {q.stdDev()}, null);
    }

    /** Propagate input uncertainty through pValueFromQ with arrays and a correlation matrix.
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return one output per component, in the plain result order; an output may be unavailable
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     * @throws IllegalArgumentException when an array length does not match the real inputs
     */
    public static List<UncertainOutput> pValueFromQPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        var outputs = Uncertain.run("p_value_from_q", new int[] {},
            new String[] {"q"},
            new String[] {"p", "z"}, values, stdDevs, correlation);
        return outputs;
    }

    /** Propagate input uncertainty through pValueQTilde, independent inputs.
     * @param q the measured input; an exact number has standard deviation 0
     * @param muOverSigma the measured input; an exact number has standard deviation 0
     * @return one output per component, in the plain result order; an output may be unavailable
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     */
    public static List<UncertainOutput> pValueQTilde(Measured q, Measured muOverSigma) {
        return pValueQTildePropagate(new double[] {q.value(), muOverSigma.value()}, new double[] {q.stdDev(), muOverSigma.stdDev()}, null);
    }

    /** Propagate input uncertainty through pValueQTilde with arrays and a correlation matrix.
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return one output per component, in the plain result order; an output may be unavailable
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     * @throws IllegalArgumentException when an array length does not match the real inputs
     */
    public static List<UncertainOutput> pValueQTildePropagate(double[] values, double[] stdDevs, double[][] correlation) {
        var outputs = Uncertain.run("p_value_q_tilde", new int[] {},
            new String[] {"q", "mu_over_sigma"},
            new String[] {"p", "z"}, values, stdDevs, correlation);
        return outputs;
    }

    /** Propagate input uncertainty through discoveryPValue, independent inputs.
     * @param n the integer count, unchanged
     * @param b the measured input; an exact number has standard deviation 0
     * @return one output per component, in the plain result order; an output may be unavailable
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     */
    public static List<UncertainOutput> discoveryPValue(int n, Measured b) {
        return discoveryPValuePropagate(n, new double[] {b.value()}, new double[] {b.stdDev()}, null);
    }

    /** Propagate input uncertainty through discoveryPValue with arrays and a correlation matrix.
     * @param n the integer count, unchanged
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return one output per component, in the plain result order; an output may be unavailable
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     * @throws IllegalArgumentException when an array length does not match the real inputs
     */
    public static List<UncertainOutput> discoveryPValuePropagate(int n, double[] values, double[] stdDevs, double[][] correlation) {
        var outputs = Uncertain.run("discovery_p_value", new int[] {n},
            new String[] {"b"},
            new String[] {"p", "z"}, values, stdDevs, correlation);
        return outputs;
    }

    /** Propagate input uncertainty through fcInterval, independent inputs.
     * @param n the integer count, unchanged
     * @param b the measured input; an exact number has standard deviation 0
     * @param cl the measured input; an exact number has standard deviation 0
     * @param step the measured input; an exact number has standard deviation 0
     * @param muMax the measured input; an exact number has standard deviation 0
     * @return one output per component, in the plain result order; an output may be unavailable
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     */
    public static List<UncertainOutput> fcInterval(int n, Measured b, Measured cl, Measured step, Measured muMax) {
        return fcIntervalPropagate(n, new double[] {b.value(), cl.value(), step.value(), muMax.value()}, new double[] {b.stdDev(), cl.stdDev(), step.stdDev(), muMax.stdDev()}, null);
    }

    /** Propagate input uncertainty through fcInterval with arrays and a correlation matrix.
     * @param n the integer count, unchanged
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return one output per component, in the plain result order; an output may be unavailable
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     * @throws IllegalArgumentException when an array length does not match the real inputs
     */
    public static List<UncertainOutput> fcIntervalPropagate(int n, double[] values, double[] stdDevs, double[][] correlation) {
        var outputs = Uncertain.run("fc_interval", new int[] {n},
            new String[] {"b", "cl", "step", "mu_max"},
            new String[] {"lower", "upper"}, values, stdDevs, correlation);
        return outputs;
    }

    /** Propagate input uncertainty through centralInterval, independent inputs.
     * @param n the integer count, unchanged
     * @param cl the measured input; an exact number has standard deviation 0
     * @return one output per component, in the plain result order; an output may be unavailable
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     */
    public static List<UncertainOutput> centralInterval(int n, Measured cl) {
        return centralIntervalPropagate(n, new double[] {cl.value()}, new double[] {cl.stdDev()}, null);
    }

    /** Propagate input uncertainty through centralInterval with arrays and a correlation matrix.
     * @param n the integer count, unchanged
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return one output per component, in the plain result order; an output may be unavailable
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     * @throws IllegalArgumentException when an array length does not match the real inputs
     */
    public static List<UncertainOutput> centralIntervalPropagate(int n, double[] values, double[] stdDevs, double[][] correlation) {
        var outputs = Uncertain.run("central_interval", new int[] {n},
            new String[] {"cl"},
            new String[] {"lower", "upper"}, values, stdDevs, correlation);
        return outputs;
    }

    /** Propagate input uncertainty through clsValues, independent inputs.
     * @param n the integer count, unchanged
     * @param s the measured input; an exact number has standard deviation 0
     * @param b the measured input; an exact number has standard deviation 0
     * @return one output per component, in the plain result order; an output may be unavailable
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     */
    public static List<UncertainOutput> clsValues(int n, Measured s, Measured b) {
        return clsValuesPropagate(n, new double[] {s.value(), b.value()}, new double[] {s.stdDev(), b.stdDev()}, null);
    }

    /** Propagate input uncertainty through clsValues with arrays and a correlation matrix.
     * @param n the integer count, unchanged
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return one output per component, in the plain result order; an output may be unavailable
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     * @throws IllegalArgumentException when an array length does not match the real inputs
     */
    public static List<UncertainOutput> clsValuesPropagate(int n, double[] values, double[] stdDevs, double[][] correlation) {
        var outputs = Uncertain.run("cls_values", new int[] {n},
            new String[] {"s", "b"},
            new String[] {"clsb", "clb", "cls"}, values, stdDevs, correlation);
        return outputs;
    }

    /** Propagate input uncertainty through clsExpectedLimits, independent inputs.
     * @param b the measured input; an exact number has standard deviation 0
     * @param cl the measured input; an exact number has standard deviation 0
     * @return one output per component, in the plain result order; an output may be unavailable
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     */
    public static List<UncertainOutput> clsExpectedLimits(Measured b, Measured cl) {
        return clsExpectedLimitsPropagate(new double[] {b.value(), cl.value()}, new double[] {b.stdDev(), cl.stdDev()}, null);
    }

    /** Propagate input uncertainty through clsExpectedLimits with arrays and a correlation matrix.
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return one output per component, in the plain result order; an output may be unavailable
     * @throws PhysStatsException when the native library rejects an input or the result has no valid uncertainty
     * @throws IllegalArgumentException when an array length does not match the real inputs
     */
    public static List<UncertainOutput> clsExpectedLimitsPropagate(double[] values, double[] stdDevs, double[][] correlation) {
        var outputs = Uncertain.run("cls_expected_limits", new int[] {},
            new String[] {"b", "cl"},
            new String[] {"minus_two_sigma", "minus_one_sigma", "median", "plus_one_sigma", "plus_two_sigma"}, values, stdDevs, correlation);
        return outputs;
    }
}
