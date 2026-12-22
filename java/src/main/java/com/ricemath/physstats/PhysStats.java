package com.ricemath.physstats;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;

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

}
