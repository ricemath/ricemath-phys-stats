// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
// Run `python3 tools/gen_kotlin.py` after a change of the Java package.
package com.ricemath.physstats.kotlin

import com.ricemath.physstats.PhysStats as JavaPhysStats

/**
 * Counting experiment statistics. Thin layer over the Java class.
 */
object PhysStats {
    /**
     * Return the C library version.
     *
     * @return version string
     */
    fun version(): String = JavaPhysStats.version()

    /**
     * Classify a native error detail code.
     *
     * @param code complete error detail code
     * @return error category
     */
    fun errorKind(code: Int): ErrorKind = JavaPhysStats.errorKind(code)

    /**
     * Name a native error category.
     *
     * @param code complete error detail code
     * @return category name from the C library
     */
    fun errorKindName(code: Int): String = JavaPhysStats.errorKindName(code)

    /**
     * Median discovery significance in Gaussian standard deviations.
     *
     * @param s s input; see the Kotlin user page for its domain and units
     * @param b b input; see the Kotlin user page for its domain and units
     * @return double result
     */
    fun asimovDiscoveryZ(s: Double, b: Double): Double = JavaPhysStats.asimovDiscoveryZ(s, b)

    /**
     * Median discovery significance in Gaussian standard deviations.
     *
     * @param s s input; see the Kotlin user page for its domain and units
     * @param b b input; see the Kotlin user page for its domain and units
     * @return float result
     */
    fun asimovDiscoveryZ(s: Float, b: Float): Float = JavaPhysStats.asimovDiscoveryZ(s, b)

    /**
     * Median discovery significance with background uncertainty.
     *
     * @param s s input; see the Kotlin user page for its domain and units
     * @param b b input; see the Kotlin user page for its domain and units
     * @param sigmaB sigmaB input; see the Kotlin user page for its domain and units
     * @return double result
     */
    fun asimovDiscoveryZUnc(s: Double, b: Double, sigmaB: Double): Double = JavaPhysStats.asimovDiscoveryZUnc(s, b, sigmaB)

    /**
     * Median discovery significance with background uncertainty.
     *
     * @param s s input; see the Kotlin user page for its domain and units
     * @param b b input; see the Kotlin user page for its domain and units
     * @param sigmaB sigmaB input; see the Kotlin user page for its domain and units
     * @return float result
     */
    fun asimovDiscoveryZUnc(s: Float, b: Float, sigmaB: Float): Float = JavaPhysStats.asimovDiscoveryZUnc(s, b, sigmaB)

    /**
     * Median exclusion significance.
     *
     * @param s s input; see the Kotlin user page for its domain and units
     * @param b b input; see the Kotlin user page for its domain and units
     * @return double result
     */
    fun asimovExclusionZ(s: Double, b: Double): Double = JavaPhysStats.asimovExclusionZ(s, b)

    /**
     * Median exclusion significance.
     *
     * @param s s input; see the Kotlin user page for its domain and units
     * @param b b input; see the Kotlin user page for its domain and units
     * @return float result
     */
    fun asimovExclusionZ(s: Float, b: Float): Float = JavaPhysStats.asimovExclusionZ(s, b)

    /**
     * Standard normal upper tail.
     *
     * @param z z input; see the Kotlin user page for its domain and units
     * @return double result
     */
    fun normalSf(z: Double): Double = JavaPhysStats.normalSf(z)

    /**
     * Standard normal upper tail.
     *
     * @param z z input; see the Kotlin user page for its domain and units
     * @return float result
     */
    fun normalSf(z: Float): Float = JavaPhysStats.normalSf(z)

    /**
     * Standard normal distribution function.
     *
     * @param z z input; see the Kotlin user page for its domain and units
     * @return double result
     */
    fun normalCdf(z: Double): Double = JavaPhysStats.normalCdf(z)

    /**
     * Standard normal distribution function.
     *
     * @param z z input; see the Kotlin user page for its domain and units
     * @return float result
     */
    fun normalCdf(z: Float): Float = JavaPhysStats.normalCdf(z)

    /**
     * One-sided Gaussian significance of a p-value.
     *
     * @param p p input; see the Kotlin user page for its domain and units
     * @return double result
     */
    fun zFromP(p: Double): Double = JavaPhysStats.zFromP(p)

    /**
     * One-sided Gaussian significance of a p-value.
     *
     * @param p p input; see the Kotlin user page for its domain and units
     * @return float result
     */
    fun zFromP(p: Float): Float = JavaPhysStats.zFromP(p)

    /**
     * Half-chi-square p-value and significance; out points to [p, z].
     *
     * @param q q input; see the Kotlin user page for its domain and units
     * @return PValueZ result
     */
    fun pValueFromQ(q: Double): PValueZ = JavaPhysStats.pValueFromQ(q)

    /**
     * Half-chi-square p-value and significance; out points to [p, z].
     *
     * @param q q input; see the Kotlin user page for its domain and units
     * @return PValueZF32 result
     */
    fun pValueFromQ(q: Float): PValueZF32 = JavaPhysStats.pValueFromQ(q)

    /**
     * Boundary-adjusted p-value and significance; out points to [p, z].
     *
     * @param q q input; see the Kotlin user page for its domain and units
     * @param muOverSigma muOverSigma input; see the Kotlin user page for its domain and units
     * @return PValueZ result
     */
    fun pValueQTilde(q: Double, muOverSigma: Double): PValueZ = JavaPhysStats.pValueQTilde(q, muOverSigma)

    /**
     * Boundary-adjusted p-value and significance; out points to [p, z].
     *
     * @param q q input; see the Kotlin user page for its domain and units
     * @param muOverSigma muOverSigma input; see the Kotlin user page for its domain and units
     * @return PValueZF32 result
     */
    fun pValueQTilde(q: Float, muOverSigma: Float): PValueZF32 = JavaPhysStats.pValueQTilde(q, muOverSigma)

    /**
     * Asymptotic CLs ratio.
     *
     * @param q q input; see the Kotlin user page for its domain and units
     * @param qAsimov qAsimov input; see the Kotlin user page for its domain and units
     * @return double result
     */
    fun clsFromQ(q: Double, qAsimov: Double): Double = JavaPhysStats.clsFromQ(q, qAsimov)

    /**
     * Asymptotic CLs ratio.
     *
     * @param q q input; see the Kotlin user page for its domain and units
     * @param qAsimov qAsimov input; see the Kotlin user page for its domain and units
     * @return float result
     */
    fun clsFromQ(q: Float, qAsimov: Float): Float = JavaPhysStats.clsFromQ(q, qAsimov)

    /**
     * Expected asymptotic CLs upper limit.
     *
     * @param sigma sigma input; see the Kotlin user page for its domain and units
     * @param cl cl input; see the Kotlin user page for its domain and units
     * @param nSigma nSigma input; see the Kotlin user page for its domain and units
     * @return double result
     */
    fun expectedClsLimit(sigma: Double, cl: Double, nSigma: Double): Double = JavaPhysStats.expectedClsLimit(sigma, cl, nSigma)

    /**
     * Expected asymptotic CLs upper limit.
     *
     * @param sigma sigma input; see the Kotlin user page for its domain and units
     * @param cl cl input; see the Kotlin user page for its domain and units
     * @param nSigma nSigma input; see the Kotlin user page for its domain and units
     * @return float result
     */
    fun expectedClsLimit(sigma: Float, cl: Float, nSigma: Float): Float = JavaPhysStats.expectedClsLimit(sigma, cl, nSigma)

    /**
     * Gross-Vitells global p-value bound.
     *
     * @param q q input; see the Kotlin user page for its domain and units
     * @param nRef nRef input; see the Kotlin user page for its domain and units
     * @param qRef qRef input; see the Kotlin user page for its domain and units
     * @return double result
     */
    fun grossVitellsPGlobal(q: Double, nRef: Double, qRef: Double): Double = JavaPhysStats.grossVitellsPGlobal(q, nRef, qRef)

    /**
     * Gross-Vitells global p-value bound.
     *
     * @param q q input; see the Kotlin user page for its domain and units
     * @param nRef nRef input; see the Kotlin user page for its domain and units
     * @param qRef qRef input; see the Kotlin user page for its domain and units
     * @return float result
     */
    fun grossVitellsPGlobal(q: Float, nRef: Float, qRef: Float): Float = JavaPhysStats.grossVitellsPGlobal(q, nRef, qRef)

    /**
     * Gross-Vitells trials factor.
     *
     * @param q q input; see the Kotlin user page for its domain and units
     * @param nRef nRef input; see the Kotlin user page for its domain and units
     * @param qRef qRef input; see the Kotlin user page for its domain and units
     * @return double result
     */
    fun trialsFactor(q: Double, nRef: Double, qRef: Double): Double = JavaPhysStats.trialsFactor(q, nRef, qRef)

    /**
     * Gross-Vitells trials factor.
     *
     * @param q q input; see the Kotlin user page for its domain and units
     * @param nRef nRef input; see the Kotlin user page for its domain and units
     * @param qRef qRef input; see the Kotlin user page for its domain and units
     * @return float result
     */
    fun trialsFactor(q: Float, nRef: Float, qRef: Float): Float = JavaPhysStats.trialsFactor(q, nRef, qRef)

    /**
     * Sidak global p-value.
     *
     * @param pLocal pLocal input; see the Kotlin user page for its domain and units
     * @param trials trials input; see the Kotlin user page for its domain and units
     * @return double result
     */
    fun sidakPGlobal(pLocal: Double, trials: Double): Double = JavaPhysStats.sidakPGlobal(pLocal, trials)

    /**
     * Sidak global p-value.
     *
     * @param pLocal pLocal input; see the Kotlin user page for its domain and units
     * @param trials trials input; see the Kotlin user page for its domain and units
     * @return float result
     */
    fun sidakPGlobal(pLocal: Float, trials: Float): Float = JavaPhysStats.sidakPGlobal(pLocal, trials)

    /**
     * Signed Li-Ma on/off significance.
     *
     * @param nOn nOn input; see the Kotlin user page for its domain and units
     * @param nOff nOff input; see the Kotlin user page for its domain and units
     * @param alpha alpha input; see the Kotlin user page for its domain and units
     * @return double result
     */
    fun liMaZ(nOn: Int, nOff: Int, alpha: Double): Double = JavaPhysStats.liMaZ(nOn, nOff, alpha)

    /**
     * Signed Li-Ma on/off significance.
     *
     * @param nOn nOn input; see the Kotlin user page for its domain and units
     * @param nOff nOff input; see the Kotlin user page for its domain and units
     * @param alpha alpha input; see the Kotlin user page for its domain and units
     * @return float result
     */
    fun liMaZ(nOn: Int, nOff: Int, alpha: Float): Float = JavaPhysStats.liMaZ(nOn, nOff, alpha)

    /**
     * Profiled background of the on/off model.
     *
     * @param nOn nOn input; see the Kotlin user page for its domain and units
     * @param nOff nOff input; see the Kotlin user page for its domain and units
     * @param tau tau input; see the Kotlin user page for its domain and units
     * @param s s input; see the Kotlin user page for its domain and units
     * @return double result
     */
    fun onoffProfileB(nOn: Int, nOff: Int, tau: Double, s: Double): Double = JavaPhysStats.onoffProfileB(nOn, nOff, tau, s)

    /**
     * Profiled background of the on/off model.
     *
     * @param nOn nOn input; see the Kotlin user page for its domain and units
     * @param nOff nOff input; see the Kotlin user page for its domain and units
     * @param tau tau input; see the Kotlin user page for its domain and units
     * @param s s input; see the Kotlin user page for its domain and units
     * @return float result
     */
    fun onoffProfileB(nOn: Int, nOff: Int, tau: Float, s: Float): Float = JavaPhysStats.onoffProfileB(nOn, nOff, tau, s)

    /**
     * On/off profile likelihood-ratio statistic.
     *
     * @param nOn nOn input; see the Kotlin user page for its domain and units
     * @param nOff nOff input; see the Kotlin user page for its domain and units
     * @param tau tau input; see the Kotlin user page for its domain and units
     * @param s s input; see the Kotlin user page for its domain and units
     * @return double result
     */
    fun onoffQ(nOn: Int, nOff: Int, tau: Double, s: Double): Double = JavaPhysStats.onoffQ(nOn, nOff, tau, s)

    /**
     * On/off profile likelihood-ratio statistic.
     *
     * @param nOn nOn input; see the Kotlin user page for its domain and units
     * @param nOff nOff input; see the Kotlin user page for its domain and units
     * @param tau tau input; see the Kotlin user page for its domain and units
     * @param s s input; see the Kotlin user page for its domain and units
     * @return float result
     */
    fun onoffQ(nOn: Int, nOff: Int, tau: Float, s: Float): Float = JavaPhysStats.onoffQ(nOn, nOff, tau, s)

    /**
     * Poisson probability mass.
     *
     * @param n n input; see the Kotlin user page for its domain and units
     * @param mu mu input; see the Kotlin user page for its domain and units
     * @return double result
     */
    fun poissonPmf(n: Int, mu: Double): Double = JavaPhysStats.poissonPmf(n, mu)

    /**
     * Poisson probability mass.
     *
     * @param n n input; see the Kotlin user page for its domain and units
     * @param mu mu input; see the Kotlin user page for its domain and units
     * @return float result
     */
    fun poissonPmf(n: Int, mu: Float): Float = JavaPhysStats.poissonPmf(n, mu)

    /**
     * Poisson distribution function.
     *
     * @param n n input; see the Kotlin user page for its domain and units
     * @param mu mu input; see the Kotlin user page for its domain and units
     * @return double result
     */
    fun poissonCdf(n: Int, mu: Double): Double = JavaPhysStats.poissonCdf(n, mu)

    /**
     * Poisson distribution function.
     *
     * @param n n input; see the Kotlin user page for its domain and units
     * @param mu mu input; see the Kotlin user page for its domain and units
     * @return float result
     */
    fun poissonCdf(n: Int, mu: Float): Float = JavaPhysStats.poissonCdf(n, mu)

    /**
     * Poisson upper tail above n.
     *
     * @param n n input; see the Kotlin user page for its domain and units
     * @param mu mu input; see the Kotlin user page for its domain and units
     * @return double result
     */
    fun poissonSf(n: Int, mu: Double): Double = JavaPhysStats.poissonSf(n, mu)

    /**
     * Poisson upper tail above n.
     *
     * @param n n input; see the Kotlin user page for its domain and units
     * @param mu mu input; see the Kotlin user page for its domain and units
     * @return float result
     */
    fun poissonSf(n: Int, mu: Float): Float = JavaPhysStats.poissonSf(n, mu)

    /**
     * CLs values; out points to three values.
     *
     * @param n n input; see the Kotlin user page for its domain and units
     * @param s s input; see the Kotlin user page for its domain and units
     * @param b b input; see the Kotlin user page for its domain and units
     * @return ClsValues result
     */
    fun clsValues(n: Int, s: Double, b: Double): ClsValues = JavaPhysStats.clsValues(n, s, b)

    /**
     * CLs values; out points to three values.
     *
     * @param n n input; see the Kotlin user page for its domain and units
     * @param s s input; see the Kotlin user page for its domain and units
     * @param b b input; see the Kotlin user page for its domain and units
     * @return ClsValuesF32 result
     */
    fun clsValues(n: Int, s: Float, b: Float): ClsValuesF32 = JavaPhysStats.clsValues(n, s, b)

    /**
     * CLs upper limit on the signal.
     *
     * @param n n input; see the Kotlin user page for its domain and units
     * @param b b input; see the Kotlin user page for its domain and units
     * @param cl cl input; see the Kotlin user page for its domain and units
     * @return double result
     */
    fun clsUpperLimit(n: Int, b: Double, cl: Double): Double = JavaPhysStats.clsUpperLimit(n, b, cl)

    /**
     * CLs upper limit on the signal.
     *
     * @param n n input; see the Kotlin user page for its domain and units
     * @param b b input; see the Kotlin user page for its domain and units
     * @param cl cl input; see the Kotlin user page for its domain and units
     * @return float result
     */
    fun clsUpperLimit(n: Int, b: Float, cl: Float): Float = JavaPhysStats.clsUpperLimit(n, b, cl)

    /**
     * Expected CLs limits; out points to five values.
     *
     * @param b b input; see the Kotlin user page for its domain and units
     * @param cl cl input; see the Kotlin user page for its domain and units
     * @return ExpectedLimits result
     */
    fun clsExpectedLimits(b: Double, cl: Double): ExpectedLimits = JavaPhysStats.clsExpectedLimits(b, cl)

    /**
     * Expected CLs limits; out points to five values.
     *
     * @param b b input; see the Kotlin user page for its domain and units
     * @param cl cl input; see the Kotlin user page for its domain and units
     * @return ExpectedLimitsF32 result
     */
    fun clsExpectedLimits(b: Float, cl: Float): ExpectedLimitsF32 = JavaPhysStats.clsExpectedLimits(b, cl)

    /**
     * Counting discovery p-value and significance; out points to [p, z].
     *
     * @param n n input; see the Kotlin user page for its domain and units
     * @param b b input; see the Kotlin user page for its domain and units
     * @return PValueZ result
     */
    fun discoveryPValue(n: Int, b: Double): PValueZ = JavaPhysStats.discoveryPValue(n, b)

    /**
     * Counting discovery p-value and significance; out points to [p, z].
     *
     * @param n n input; see the Kotlin user page for its domain and units
     * @param b b input; see the Kotlin user page for its domain and units
     * @return PValueZF32 result
     */
    fun discoveryPValue(n: Int, b: Float): PValueZF32 = JavaPhysStats.discoveryPValue(n, b)

    /**
     * Likelihood-ratio discovery significance.
     *
     * @param n n input; see the Kotlin user page for its domain and units
     * @param b b input; see the Kotlin user page for its domain and units
     * @return double result
     */
    fun lrDiscoveryZ(n: Int, b: Double): Double = JavaPhysStats.lrDiscoveryZ(n, b)

    /**
     * Likelihood-ratio discovery significance.
     *
     * @param n n input; see the Kotlin user page for its domain and units
     * @param b b input; see the Kotlin user page for its domain and units
     * @return float result
     */
    fun lrDiscoveryZ(n: Int, b: Float): Float = JavaPhysStats.lrDiscoveryZ(n, b)

    /**
     * Smallest count that reaches the significance; out is a u32.
     *
     * @param b b input; see the Kotlin user page for its domain and units
     * @param z z input; see the Kotlin user page for its domain and units
     * @return int result
     */
    fun discoveryCount(b: Double, z: Double): Int = JavaPhysStats.discoveryCount(b, z)

    /**
     * Smallest count that reaches the significance; out is a u32.
     *
     * @param b b input; see the Kotlin user page for its domain and units
     * @param z z input; see the Kotlin user page for its domain and units
     * @return int result
     */
    fun discoveryCount(b: Float, z: Float): Int = JavaPhysStats.discoveryCount(b, z)

    /**
     * Feldman-Cousins acceptance region; out points to two counts.
     *
     * @param mu mu input; see the Kotlin user page for its domain and units
     * @param b b input; see the Kotlin user page for its domain and units
     * @param cl cl input; see the Kotlin user page for its domain and units
     * @return CountInterval result
     */
    fun fcAcceptance(mu: Double, b: Double, cl: Double): CountInterval = JavaPhysStats.fcAcceptance(mu, b, cl)

    /**
     * Feldman-Cousins acceptance region; out points to two counts.
     *
     * @param mu mu input; see the Kotlin user page for its domain and units
     * @param b b input; see the Kotlin user page for its domain and units
     * @param cl cl input; see the Kotlin user page for its domain and units
     * @return CountInterval result
     */
    fun fcAcceptance(mu: Float, b: Float, cl: Float): CountInterval = JavaPhysStats.fcAcceptance(mu, b, cl)

    /**
     * Feldman-Cousins interval; out points to two values.
     *
     * @param n n input; see the Kotlin user page for its domain and units
     * @param b b input; see the Kotlin user page for its domain and units
     * @param cl cl input; see the Kotlin user page for its domain and units
     * @param step step input; see the Kotlin user page for its domain and units
     * @param muMax muMax input; see the Kotlin user page for its domain and units
     * @return Interval result
     */
    fun fcInterval(n: Int, b: Double, cl: Double, step: Double, muMax: Double): Interval = JavaPhysStats.fcInterval(n, b, cl, step, muMax)

    /**
     * Feldman-Cousins interval; out points to two values.
     *
     * @param n n input; see the Kotlin user page for its domain and units
     * @param b b input; see the Kotlin user page for its domain and units
     * @param cl cl input; see the Kotlin user page for its domain and units
     * @param step step input; see the Kotlin user page for its domain and units
     * @param muMax muMax input; see the Kotlin user page for its domain and units
     * @return IntervalF32 result
     */
    fun fcInterval(n: Int, b: Float, cl: Float, step: Float, muMax: Float): IntervalF32 = JavaPhysStats.fcInterval(n, b, cl, step, muMax)

    /**
     * Limits of the ratio of two counts. The upper limit may be absent: the native call then gives NaN with status absent_limit and Java throws.
     *
     * @param a first count
     * @param b second count
     * @param exposureA exposure of the first count
     * @param exposureB exposure of the second count
     * @param cl confidence level
     * @param method 0 exact, 1 wilson, 2 bayes
     * @param priorA prior for the first count
     * @param priorB prior for the second count
     * @return Interval result
     */
    fun countRatioInterval(a: Int, b: Int, exposureA: Double, exposureB: Double, cl: Double, method: Int = 0, priorA: Double = 0.5, priorB: Double = 0.5): Interval = JavaPhysStats.countRatioInterval(a, b, exposureA, exposureB, cl, method, priorA, priorB)

    /**
     * Limits of the ratio of two counts. The upper limit may be absent: the native call then gives NaN with status absent_limit and Java throws.
     *
     * @param a first count
     * @param b second count
     * @param exposureA exposure of the first count
     * @param exposureB exposure of the second count
     * @param cl confidence level
     * @param method 0 exact, 1 wilson, 2 bayes
     * @param priorA prior for the first count
     * @param priorB prior for the second count
     * @return IntervalF32 result
     */
    fun countRatioInterval(a: Int, b: Int, exposureA: Float, exposureB: Float, cl: Float, method: Int = 0, priorA: Float = 0.5f, priorB: Float = 0.5f): IntervalF32 = JavaPhysStats.countRatioInterval(a, b, exposureA, exposureB, cl, method, priorA, priorB)

    /**
     * Limits of the hardness ratio, inside [-1, 1]. No limit is absent.
     *
     * @param hard first count
     * @param soft second count
     * @param exposureHard exposure of the first count
     * @param exposureSoft exposure of the second count
     * @param cl confidence level
     * @param method 0 exact, 1 wilson, 2 bayes
     * @param priorA prior for the first count
     * @param priorB prior for the second count
     * @return Interval result
     */
    fun hardnessRatioInterval(hard: Int, soft: Int, exposureHard: Double, exposureSoft: Double, cl: Double, method: Int = 0, priorA: Double = 0.5, priorB: Double = 0.5): Interval = JavaPhysStats.hardnessRatioInterval(hard, soft, exposureHard, exposureSoft, cl, method, priorA, priorB)

    /**
     * Limits of the hardness ratio, inside [-1, 1]. No limit is absent.
     *
     * @param hard first count
     * @param soft second count
     * @param exposureHard exposure of the first count
     * @param exposureSoft exposure of the second count
     * @param cl confidence level
     * @param method 0 exact, 1 wilson, 2 bayes
     * @param priorA prior for the first count
     * @param priorB prior for the second count
     * @return IntervalF32 result
     */
    fun hardnessRatioInterval(hard: Int, soft: Int, exposureHard: Float, exposureSoft: Float, cl: Float, method: Int = 0, priorA: Float = 0.5f, priorB: Float = 0.5f): IntervalF32 = JavaPhysStats.hardnessRatioInterval(hard, soft, exposureHard, exposureSoft, cl, method, priorA, priorB)

    /**
     * Classical Poisson upper limit.
     *
     * @param n n input; see the Kotlin user page for its domain and units
     * @param cl cl input; see the Kotlin user page for its domain and units
     * @return double result
     */
    fun upperLimit(n: Int, cl: Double): Double = JavaPhysStats.upperLimit(n, cl)

    /**
     * Classical Poisson upper limit.
     *
     * @param n n input; see the Kotlin user page for its domain and units
     * @param cl cl input; see the Kotlin user page for its domain and units
     * @return float result
     */
    fun upperLimit(n: Int, cl: Float): Float = JavaPhysStats.upperLimit(n, cl)

    /**
     * Classical Poisson lower limit.
     *
     * @param n n input; see the Kotlin user page for its domain and units
     * @param cl cl input; see the Kotlin user page for its domain and units
     * @return double result
     */
    fun lowerLimit(n: Int, cl: Double): Double = JavaPhysStats.lowerLimit(n, cl)

    /**
     * Classical Poisson lower limit.
     *
     * @param n n input; see the Kotlin user page for its domain and units
     * @param cl cl input; see the Kotlin user page for its domain and units
     * @return float result
     */
    fun lowerLimit(n: Int, cl: Float): Float = JavaPhysStats.lowerLimit(n, cl)

    /**
     * Central Poisson interval; out points to two values.
     *
     * @param n n input; see the Kotlin user page for its domain and units
     * @param cl cl input; see the Kotlin user page for its domain and units
     * @return Interval result
     */
    fun centralInterval(n: Int, cl: Double): Interval = JavaPhysStats.centralInterval(n, cl)

    /**
     * Central Poisson interval; out points to two values.
     *
     * @param n n input; see the Kotlin user page for its domain and units
     * @param cl cl input; see the Kotlin user page for its domain and units
     * @return IntervalF32 result
     */
    fun centralInterval(n: Int, cl: Float): IntervalF32 = JavaPhysStats.centralInterval(n, cl)

    /**
     * Regularized incomplete beta function.
     *
     * @param x the point, 0 to 1
     * @param a the first shape, above 0
     * @param b the second shape, above 0
     * @return the value of the function, 0 to 1
     */
    fun betaCdf(x: Double, a: Double, b: Double): Double = JavaPhysStats.betaCdf(x, a, b)

    /**
     * Regularized incomplete beta function, single precision.
     *
     * @param x the point, 0 to 1
     * @param a the first shape, above 0
     * @param b the second shape, above 0
     * @return the value of the function, 0 to 1
     */
    fun betaCdf(x: Float, a: Float, b: Float): Float = JavaPhysStats.betaCdf(x, a, b)

    /**
     * Beta quantile, the inverse of betaCdf.
     *
     * @param p the probability, 0 to 1
     * @param a the first shape, above 0
     * @param b the second shape, above 0
     * @return the point x with betaCdf(x, a, b) equal to p
     */
    fun betaQuantile(p: Double, a: Double, b: Double): Double = JavaPhysStats.betaQuantile(p, a, b)

    /**
     * Beta quantile, single precision.
     *
     * @param p the probability, 0 to 1
     * @param a the first shape, above 0
     * @param b the second shape, above 0
     * @return the point x with betaCdf(x, a, b) equal to p
     */
    fun betaQuantile(p: Float, a: Float, b: Float): Float = JavaPhysStats.betaQuantile(p, a, b)

    /**
     * Bayesian credible interval of the fraction k/n.
     *
     * @param k the number of successes, 0 to n
     * @param n the number of trials
     * @param cl the credible level, above 0 and below 1
     * @param priorA the first shape of the beta prior, above 0 (1 for a uniform prior)
     * @param priorB the second shape of the beta prior, above 0 (1 for a uniform prior)
     * @return the lower and upper end of the interval
     */
    fun fractionIntervalBayes(k: Int, n: Int, cl: Double, priorA: Double, priorB: Double): Interval = JavaPhysStats.fractionIntervalBayes(k, n, cl, priorA, priorB)

    /**
     * Bayesian credible interval of the fraction k/n, single precision.
     *
     * @param k the number of successes, 0 to n
     * @param n the number of trials
     * @param cl the credible level, above 0 and below 1
     * @param priorA the first shape of the beta prior, above 0 (1 for a uniform prior)
     * @param priorB the second shape of the beta prior, above 0 (1 for a uniform prior)
     * @return the lower and upper end of the interval
     */
    fun fractionIntervalBayes(k: Int, n: Int, cl: Float, priorA: Float, priorB: Float): IntervalF32 = JavaPhysStats.fractionIntervalBayes(k, n, cl, priorA, priorB)

    /**
     * Median of the Bayesian posterior of the fraction k/n.
     *
     * @param k the number of successes, 0 to n
     * @param n the number of trials
     * @param priorA the first shape of the beta prior, above 0 (1 for a uniform prior)
     * @param priorB the second shape of the beta prior, above 0 (1 for a uniform prior)
     * @return the median of the fraction
     */
    fun fractionMedianBayes(k: Int, n: Int, priorA: Double, priorB: Double): Double = JavaPhysStats.fractionMedianBayes(k, n, priorA, priorB)

    /**
     * Median of the Bayesian posterior of the fraction k/n, single precision.
     *
     * @param k the number of successes, 0 to n
     * @param n the number of trials
     * @param priorA the first shape of the beta prior, above 0 (1 for a uniform prior)
     * @param priorB the second shape of the beta prior, above 0 (1 for a uniform prior)
     * @return the median of the fraction
     */
    fun fractionMedianBayes(k: Int, n: Int, priorA: Float, priorB: Float): Float = JavaPhysStats.fractionMedianBayes(k, n, priorA, priorB)

    /**
     * Exact (Clopper-Pearson) interval of the fraction k/n.
     *
     * @param k the number of successes, 0 to n
     * @param n the number of trials
     * @param cl the confidence level, above 0 and below 1
     * @return the lower and upper end of the interval
     */
    fun fractionIntervalExact(k: Int, n: Int, cl: Double): Interval = JavaPhysStats.fractionIntervalExact(k, n, cl)

    /**
     * Exact (Clopper-Pearson) interval of the fraction k/n, single precision.
     *
     * @param k the number of successes, 0 to n
     * @param n the number of trials
     * @param cl the confidence level, above 0 and below 1
     * @return the lower and upper end of the interval
     */
    fun fractionIntervalExact(k: Int, n: Int, cl: Float): IntervalF32 = JavaPhysStats.fractionIntervalExact(k, n, cl)

    /**
     * Wilson score interval of the fraction k/n.
     *
     * @param k the number of successes, 0 to n
     * @param n the number of trials
     * @param cl the confidence level, above 0 and below 1
     * @return the lower and upper end of the interval
     */
    fun fractionIntervalWilson(k: Int, n: Int, cl: Double): Interval = JavaPhysStats.fractionIntervalWilson(k, n, cl)

    /**
     * Wilson score interval of the fraction k/n, single precision.
     *
     * @param k the number of successes, 0 to n
     * @param n the number of trials
     * @param cl the confidence level, above 0 and below 1
     * @return the lower and upper end of the interval
     */
    fun fractionIntervalWilson(k: Int, n: Int, cl: Float): IntervalF32 = JavaPhysStats.fractionIntervalWilson(k, n, cl)

    /**
     * Cash statistic of counts against a model.
     *
     * @param counts the counts of the bins
     * @param model the expected counts of the bins, above 0, as many as the counts
     * @return the Cash statistic
     */
    fun cash(counts: IntArray, model: DoubleArray): Double = JavaPhysStats.cash(counts, model)

    /**
     * Cash statistic of counts against a model, single precision.
     *
     * @param counts the counts of the bins
     * @param model the expected counts of the bins, above 0, as many as the counts
     * @return the Cash statistic
     */
    fun cash(counts: IntArray, model: FloatArray): Float = JavaPhysStats.cash(counts, model)

    /**
     * C statistic (Cash minus the saturated term) of counts against a model.
     *
     * @param counts the counts of the bins
     * @param model the expected counts of the bins, above 0, as many as the counts
     * @return the C statistic
     */
    fun cstat(counts: IntArray, model: DoubleArray): Double = JavaPhysStats.cstat(counts, model)

    /**
     * C statistic of counts against a model, single precision.
     *
     * @param counts the counts of the bins
     * @param model the expected counts of the bins, above 0, as many as the counts
     * @return the C statistic
     */
    fun cstat(counts: IntArray, model: FloatArray): Float = JavaPhysStats.cstat(counts, model)

    /**
     * Expected value and standard deviation of the C statistic.
     *
     * @param model the expected counts of the bins, above 0
     * @return the expected value as lower and the standard deviation as upper
     */
    fun cstatExpected(model: DoubleArray): Interval = JavaPhysStats.cstatExpected(model)

    /**
     * Expected value and standard deviation of the C statistic, single precision.
     *
     * @param model the expected counts of the bins, above 0
     * @return the expected value as lower and the standard deviation as upper
     */
    fun cstatExpected(model: FloatArray): IntervalF32 = JavaPhysStats.cstatExpected(model)

    /**
     * W statistic of on and off counts.
     *
     * @param onCounts the counts in the on region
     * @param offCounts the counts in the off region, as many as the on counts
     * @param modelSignal the expected signal of the bins, as many as the on counts
     * @param tau the ratio of the off exposure to the on exposure, above 0
     * @return the W statistic
     */
    fun wstat(onCounts: IntArray, offCounts: IntArray, modelSignal: DoubleArray, tau: Double): Double = JavaPhysStats.wstat(onCounts, offCounts, modelSignal, tau)

    /**
     * W statistic of on and off counts, single precision.
     *
     * @param onCounts the counts in the on region
     * @param offCounts the counts in the off region, as many as the on counts
     * @param modelSignal the expected signal of the bins, as many as the on counts
     * @param tau the ratio of the off exposure to the on exposure, above 0
     * @return the W statistic
     */
    fun wstat(onCounts: IntArray, offCounts: IntArray, modelSignal: FloatArray, tau: Float): Float = JavaPhysStats.wstat(onCounts, offCounts, modelSignal, tau)

    /**
     * Binomial on/off p-value.
     *
     * @param nOn nOn input; see the Kotlin user page for its domain and units
     * @param nOff nOff input; see the Kotlin user page for its domain and units
     * @param tau tau input; see the Kotlin user page for its domain and units
     * @return double result
     */
    fun onoffPBi(nOn: Int, nOff: Int, tau: Double): Double = JavaPhysStats.onoffPBi(nOn, nOff, tau)

    /**
     * Binomial on/off p-value.
     *
     * @param nOn nOn input; see the Kotlin user page for its domain and units
     * @param nOff nOff input; see the Kotlin user page for its domain and units
     * @param tau tau input; see the Kotlin user page for its domain and units
     * @return float result
     */
    fun onoffPBi(nOn: Int, nOff: Int, tau: Float): Float = JavaPhysStats.onoffPBi(nOn, nOff, tau)

    /**
     * Binomial on/off significance.
     *
     * @param nOn nOn input; see the Kotlin user page for its domain and units
     * @param nOff nOff input; see the Kotlin user page for its domain and units
     * @param tau tau input; see the Kotlin user page for its domain and units
     * @return double result
     */
    fun onoffZBi(nOn: Int, nOff: Int, tau: Double): Double = JavaPhysStats.onoffZBi(nOn, nOff, tau)

    /**
     * Binomial on/off significance.
     *
     * @param nOn nOn input; see the Kotlin user page for its domain and units
     * @param nOff nOff input; see the Kotlin user page for its domain and units
     * @param tau tau input; see the Kotlin user page for its domain and units
     * @return float result
     */
    fun onoffZBi(nOn: Int, nOff: Int, tau: Float): Float = JavaPhysStats.onoffZBi(nOn, nOff, tau)

    /**
     * Gaussian Feldman-Cousins acceptance range, as two values.
     *
     * @param m m input; see the Kotlin user page for its domain and units
     * @param cl cl input; see the Kotlin user page for its domain and units
     * @return Interval result
     */
    fun fcGaussAcceptance(m: Double, cl: Double): Interval = JavaPhysStats.fcGaussAcceptance(m, cl)

    /**
     * Gaussian Feldman-Cousins acceptance range, as two values.
     *
     * @param m m input; see the Kotlin user page for its domain and units
     * @param cl cl input; see the Kotlin user page for its domain and units
     * @return IntervalF32 result
     */
    fun fcGaussAcceptance(m: Float, cl: Float): IntervalF32 = JavaPhysStats.fcGaussAcceptance(m, cl)

    /**
     * Gaussian Feldman-Cousins interval, as two values.
     *
     * @param x x input; see the Kotlin user page for its domain and units
     * @param cl cl input; see the Kotlin user page for its domain and units
     * @return Interval result
     */
    fun fcGaussInterval(x: Double, cl: Double): Interval = JavaPhysStats.fcGaussInterval(x, cl)

    /**
     * Gaussian Feldman-Cousins interval, as two values.
     *
     * @param x x input; see the Kotlin user page for its domain and units
     * @param cl cl input; see the Kotlin user page for its domain and units
     * @return IntervalF32 result
     */
    fun fcGaussInterval(x: Float, cl: Float): IntervalF32 = JavaPhysStats.fcGaussInterval(x, cl)

    /**
     * Gaussian Feldman-Cousins interval for a standard deviation, as two values.
     *
     * @param x x input; see the Kotlin user page for its domain and units
     * @param sigma sigma input; see the Kotlin user page for its domain and units
     * @param cl cl input; see the Kotlin user page for its domain and units
     * @return Interval result
     */
    fun fcGaussIntervalSigma(x: Double, sigma: Double, cl: Double): Interval = JavaPhysStats.fcGaussIntervalSigma(x, sigma, cl)

    /**
     * Gaussian Feldman-Cousins interval for a standard deviation, as two values.
     *
     * @param x x input; see the Kotlin user page for its domain and units
     * @param sigma sigma input; see the Kotlin user page for its domain and units
     * @param cl cl input; see the Kotlin user page for its domain and units
     * @return IntervalF32 result
     */
    fun fcGaussIntervalSigma(x: Float, sigma: Float, cl: Float): IntervalF32 = JavaPhysStats.fcGaussIntervalSigma(x, sigma, cl)

    /**
     * Propagate input uncertainty through asimovDiscoveryZ, independent inputs.
     *
     * @param s the measured input; an exact number has standard deviation 0
     * @param b the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun asimovDiscoveryZ(s: Measured, b: Measured): UncertainResult = JavaPhysStats.asimovDiscoveryZ(s, b)

    /**
     * Propagate input uncertainty through asimovDiscoveryZ with arrays and a correlation matrix.
     *
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun asimovDiscoveryZPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaPhysStats.asimovDiscoveryZPropagate(values, stdDevs, correlation)

    /**
     * Propagate input uncertainty through asimovDiscoveryZUnc, independent inputs.
     *
     * @param s the measured input; an exact number has standard deviation 0
     * @param b the measured input; an exact number has standard deviation 0
     * @param sigmaB the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun asimovDiscoveryZUnc(s: Measured, b: Measured, sigmaB: Measured): UncertainResult = JavaPhysStats.asimovDiscoveryZUnc(s, b, sigmaB)

    /**
     * Propagate input uncertainty through asimovDiscoveryZUnc with arrays and a correlation matrix.
     *
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun asimovDiscoveryZUncPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaPhysStats.asimovDiscoveryZUncPropagate(values, stdDevs, correlation)

    /**
     * Propagate input uncertainty through asimovExclusionZ, independent inputs.
     *
     * @param s the measured input; an exact number has standard deviation 0
     * @param b the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun asimovExclusionZ(s: Measured, b: Measured): UncertainResult = JavaPhysStats.asimovExclusionZ(s, b)

    /**
     * Propagate input uncertainty through asimovExclusionZ with arrays and a correlation matrix.
     *
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun asimovExclusionZPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaPhysStats.asimovExclusionZPropagate(values, stdDevs, correlation)

    /**
     * Propagate input uncertainty through normalSf, independent inputs.
     *
     * @param z the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun normalSf(z: Measured): UncertainResult = JavaPhysStats.normalSf(z)

    /**
     * Propagate input uncertainty through normalSf with arrays and a correlation matrix.
     *
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun normalSfPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaPhysStats.normalSfPropagate(values, stdDevs, correlation)

    /**
     * Propagate input uncertainty through normalCdf, independent inputs.
     *
     * @param z the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun normalCdf(z: Measured): UncertainResult = JavaPhysStats.normalCdf(z)

    /**
     * Propagate input uncertainty through normalCdf with arrays and a correlation matrix.
     *
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun normalCdfPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaPhysStats.normalCdfPropagate(values, stdDevs, correlation)

    /**
     * Propagate input uncertainty through zFromP, independent inputs.
     *
     * @param p the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun zFromP(p: Measured): UncertainResult = JavaPhysStats.zFromP(p)

    /**
     * Propagate input uncertainty through zFromP with arrays and a correlation matrix.
     *
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun zFromPPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaPhysStats.zFromPPropagate(values, stdDevs, correlation)

    /**
     * Propagate input uncertainty through clsFromQ, independent inputs.
     *
     * @param q the measured input; an exact number has standard deviation 0
     * @param qAsimov the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun clsFromQ(q: Measured, qAsimov: Measured): UncertainResult = JavaPhysStats.clsFromQ(q, qAsimov)

    /**
     * Propagate input uncertainty through clsFromQ with arrays and a correlation matrix.
     *
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun clsFromQPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaPhysStats.clsFromQPropagate(values, stdDevs, correlation)

    /**
     * Propagate input uncertainty through expectedClsLimit, independent inputs.
     *
     * @param sigma the measured input; an exact number has standard deviation 0
     * @param cl the measured input; an exact number has standard deviation 0
     * @param nSigma the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun expectedClsLimit(sigma: Measured, cl: Measured, nSigma: Measured): UncertainResult = JavaPhysStats.expectedClsLimit(sigma, cl, nSigma)

    /**
     * Propagate input uncertainty through expectedClsLimit with arrays and a correlation matrix.
     *
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun expectedClsLimitPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaPhysStats.expectedClsLimitPropagate(values, stdDevs, correlation)

    /**
     * Propagate input uncertainty through grossVitellsPGlobal, independent inputs.
     *
     * @param q the measured input; an exact number has standard deviation 0
     * @param nRef the measured input; an exact number has standard deviation 0
     * @param qRef the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun grossVitellsPGlobal(q: Measured, nRef: Measured, qRef: Measured): UncertainResult = JavaPhysStats.grossVitellsPGlobal(q, nRef, qRef)

    /**
     * Propagate input uncertainty through grossVitellsPGlobal with arrays and a correlation matrix.
     *
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun grossVitellsPGlobalPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaPhysStats.grossVitellsPGlobalPropagate(values, stdDevs, correlation)

    /**
     * Propagate input uncertainty through trialsFactor, independent inputs.
     *
     * @param q the measured input; an exact number has standard deviation 0
     * @param nRef the measured input; an exact number has standard deviation 0
     * @param qRef the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun trialsFactor(q: Measured, nRef: Measured, qRef: Measured): UncertainResult = JavaPhysStats.trialsFactor(q, nRef, qRef)

    /**
     * Propagate input uncertainty through trialsFactor with arrays and a correlation matrix.
     *
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun trialsFactorPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaPhysStats.trialsFactorPropagate(values, stdDevs, correlation)

    /**
     * Propagate input uncertainty through sidakPGlobal, independent inputs.
     *
     * @param pLocal the measured input; an exact number has standard deviation 0
     * @param trials the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun sidakPGlobal(pLocal: Measured, trials: Measured): UncertainResult = JavaPhysStats.sidakPGlobal(pLocal, trials)

    /**
     * Propagate input uncertainty through sidakPGlobal with arrays and a correlation matrix.
     *
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun sidakPGlobalPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaPhysStats.sidakPGlobalPropagate(values, stdDevs, correlation)

    /**
     * Propagate input uncertainty through liMaZ, independent inputs.
     *
     * @param nOn the integer count, unchanged
     * @param nOff the integer count, unchanged
     * @param alpha the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun liMaZ(nOn: Int, nOff: Int, alpha: Measured): UncertainResult = JavaPhysStats.liMaZ(nOn, nOff, alpha)

    /**
     * Propagate input uncertainty through liMaZ with arrays and a correlation matrix.
     *
     * @param nOn the integer count, unchanged
     * @param nOff the integer count, unchanged
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun liMaZPropagate(nOn: Int, nOff: Int, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaPhysStats.liMaZPropagate(nOn, nOff, values, stdDevs, correlation)

    /**
     * Propagate input uncertainty through onoffProfileB, independent inputs.
     *
     * @param nOn the integer count, unchanged
     * @param nOff the integer count, unchanged
     * @param tau the measured input; an exact number has standard deviation 0
     * @param s the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun onoffProfileB(nOn: Int, nOff: Int, tau: Measured, s: Measured): UncertainResult = JavaPhysStats.onoffProfileB(nOn, nOff, tau, s)

    /**
     * Propagate input uncertainty through onoffProfileB with arrays and a correlation matrix.
     *
     * @param nOn the integer count, unchanged
     * @param nOff the integer count, unchanged
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun onoffProfileBPropagate(nOn: Int, nOff: Int, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaPhysStats.onoffProfileBPropagate(nOn, nOff, values, stdDevs, correlation)

    /**
     * Propagate input uncertainty through onoffQ, independent inputs.
     *
     * @param nOn the integer count, unchanged
     * @param nOff the integer count, unchanged
     * @param tau the measured input; an exact number has standard deviation 0
     * @param s the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun onoffQ(nOn: Int, nOff: Int, tau: Measured, s: Measured): UncertainResult = JavaPhysStats.onoffQ(nOn, nOff, tau, s)

    /**
     * Propagate input uncertainty through onoffQ with arrays and a correlation matrix.
     *
     * @param nOn the integer count, unchanged
     * @param nOff the integer count, unchanged
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun onoffQPropagate(nOn: Int, nOff: Int, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaPhysStats.onoffQPropagate(nOn, nOff, values, stdDevs, correlation)

    /**
     * Propagate input uncertainty through poissonPmf, independent inputs.
     *
     * @param n the integer count, unchanged
     * @param mu the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun poissonPmf(n: Int, mu: Measured): UncertainResult = JavaPhysStats.poissonPmf(n, mu)

    /**
     * Propagate input uncertainty through poissonPmf with arrays and a correlation matrix.
     *
     * @param n the integer count, unchanged
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun poissonPmfPropagate(n: Int, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaPhysStats.poissonPmfPropagate(n, values, stdDevs, correlation)

    /**
     * Propagate input uncertainty through poissonCdf, independent inputs.
     *
     * @param n the integer count, unchanged
     * @param mu the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun poissonCdf(n: Int, mu: Measured): UncertainResult = JavaPhysStats.poissonCdf(n, mu)

    /**
     * Propagate input uncertainty through poissonCdf with arrays and a correlation matrix.
     *
     * @param n the integer count, unchanged
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun poissonCdfPropagate(n: Int, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaPhysStats.poissonCdfPropagate(n, values, stdDevs, correlation)

    /**
     * Propagate input uncertainty through poissonSf, independent inputs.
     *
     * @param n the integer count, unchanged
     * @param mu the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun poissonSf(n: Int, mu: Measured): UncertainResult = JavaPhysStats.poissonSf(n, mu)

    /**
     * Propagate input uncertainty through poissonSf with arrays and a correlation matrix.
     *
     * @param n the integer count, unchanged
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun poissonSfPropagate(n: Int, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaPhysStats.poissonSfPropagate(n, values, stdDevs, correlation)

    /**
     * Propagate input uncertainty through clsUpperLimit, independent inputs.
     *
     * @param n the integer count, unchanged
     * @param b the measured input; an exact number has standard deviation 0
     * @param cl the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun clsUpperLimit(n: Int, b: Measured, cl: Measured): UncertainResult = JavaPhysStats.clsUpperLimit(n, b, cl)

    /**
     * Propagate input uncertainty through clsUpperLimit with arrays and a correlation matrix.
     *
     * @param n the integer count, unchanged
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun clsUpperLimitPropagate(n: Int, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaPhysStats.clsUpperLimitPropagate(n, values, stdDevs, correlation)

    /**
     * Propagate input uncertainty through lrDiscoveryZ, independent inputs.
     *
     * @param n the integer count, unchanged
     * @param b the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun lrDiscoveryZ(n: Int, b: Measured): UncertainResult = JavaPhysStats.lrDiscoveryZ(n, b)

    /**
     * Propagate input uncertainty through lrDiscoveryZ with arrays and a correlation matrix.
     *
     * @param n the integer count, unchanged
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun lrDiscoveryZPropagate(n: Int, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaPhysStats.lrDiscoveryZPropagate(n, values, stdDevs, correlation)

    /**
     * Propagate input uncertainty through upperLimit, independent inputs.
     *
     * @param n the integer count, unchanged
     * @param cl the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun upperLimit(n: Int, cl: Measured): UncertainResult = JavaPhysStats.upperLimit(n, cl)

    /**
     * Propagate input uncertainty through upperLimit with arrays and a correlation matrix.
     *
     * @param n the integer count, unchanged
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun upperLimitPropagate(n: Int, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaPhysStats.upperLimitPropagate(n, values, stdDevs, correlation)

    /**
     * Propagate input uncertainty through lowerLimit, independent inputs.
     *
     * @param n the integer count, unchanged
     * @param cl the measured input; an exact number has standard deviation 0
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun lowerLimit(n: Int, cl: Measured): UncertainResult = JavaPhysStats.lowerLimit(n, cl)

    /**
     * Propagate input uncertainty through lowerLimit with arrays and a correlation matrix.
     *
     * @param n the integer count, unchanged
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return the value, the standard deviation, the gradient and the warnings
     */
    fun lowerLimitPropagate(n: Int, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaPhysStats.lowerLimitPropagate(n, values, stdDevs, correlation)

    /**
     * Propagate input uncertainty through pValueFromQ, independent inputs.
     *
     * @param q the measured input; an exact number has standard deviation 0
     * @return one output per component, in the plain result order; an output may be unavailable
     */
    fun pValueFromQ(q: Measured): List<UncertainOutput> = JavaPhysStats.pValueFromQ(q)

    /**
     * Propagate input uncertainty through pValueFromQ with arrays and a correlation matrix.
     *
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return one output per component, in the plain result order; an output may be unavailable
     */
    fun pValueFromQPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): List<UncertainOutput> = JavaPhysStats.pValueFromQPropagate(values, stdDevs, correlation)

    /**
     * Propagate input uncertainty through pValueQTilde, independent inputs.
     *
     * @param q the measured input; an exact number has standard deviation 0
     * @param muOverSigma the measured input; an exact number has standard deviation 0
     * @return one output per component, in the plain result order; an output may be unavailable
     */
    fun pValueQTilde(q: Measured, muOverSigma: Measured): List<UncertainOutput> = JavaPhysStats.pValueQTilde(q, muOverSigma)

    /**
     * Propagate input uncertainty through pValueQTilde with arrays and a correlation matrix.
     *
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return one output per component, in the plain result order; an output may be unavailable
     */
    fun pValueQTildePropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): List<UncertainOutput> = JavaPhysStats.pValueQTildePropagate(values, stdDevs, correlation)

    /**
     * Propagate input uncertainty through discoveryPValue, independent inputs.
     *
     * @param n the integer count, unchanged
     * @param b the measured input; an exact number has standard deviation 0
     * @return one output per component, in the plain result order; an output may be unavailable
     */
    fun discoveryPValue(n: Int, b: Measured): List<UncertainOutput> = JavaPhysStats.discoveryPValue(n, b)

    /**
     * Propagate input uncertainty through discoveryPValue with arrays and a correlation matrix.
     *
     * @param n the integer count, unchanged
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return one output per component, in the plain result order; an output may be unavailable
     */
    fun discoveryPValuePropagate(n: Int, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): List<UncertainOutput> = JavaPhysStats.discoveryPValuePropagate(n, values, stdDevs, correlation)

    /**
     * Propagate input uncertainty through fcInterval, independent inputs.
     *
     * @param n the integer count, unchanged
     * @param b the measured input; an exact number has standard deviation 0
     * @param cl the measured input; an exact number has standard deviation 0
     * @param step the measured input; an exact number has standard deviation 0
     * @param muMax the measured input; an exact number has standard deviation 0
     * @return one output per component, in the plain result order; an output may be unavailable
     */
    fun fcInterval(n: Int, b: Measured, cl: Measured, step: Measured, muMax: Measured): List<UncertainOutput> = JavaPhysStats.fcInterval(n, b, cl, step, muMax)

    /**
     * Propagate input uncertainty through fcInterval with arrays and a correlation matrix.
     *
     * @param n the integer count, unchanged
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return one output per component, in the plain result order; an output may be unavailable
     */
    fun fcIntervalPropagate(n: Int, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): List<UncertainOutput> = JavaPhysStats.fcIntervalPropagate(n, values, stdDevs, correlation)

    /**
     * Propagate input uncertainty through centralInterval, independent inputs.
     *
     * @param n the integer count, unchanged
     * @param cl the measured input; an exact number has standard deviation 0
     * @return one output per component, in the plain result order; an output may be unavailable
     */
    fun centralInterval(n: Int, cl: Measured): List<UncertainOutput> = JavaPhysStats.centralInterval(n, cl)

    /**
     * Propagate input uncertainty through centralInterval with arrays and a correlation matrix.
     *
     * @param n the integer count, unchanged
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return one output per component, in the plain result order; an output may be unavailable
     */
    fun centralIntervalPropagate(n: Int, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): List<UncertainOutput> = JavaPhysStats.centralIntervalPropagate(n, values, stdDevs, correlation)

    /**
     * Propagate input uncertainty through clsValues, independent inputs.
     *
     * @param n the integer count, unchanged
     * @param s the measured input; an exact number has standard deviation 0
     * @param b the measured input; an exact number has standard deviation 0
     * @return one output per component, in the plain result order; an output may be unavailable
     */
    fun clsValues(n: Int, s: Measured, b: Measured): List<UncertainOutput> = JavaPhysStats.clsValues(n, s, b)

    /**
     * Propagate input uncertainty through clsValues with arrays and a correlation matrix.
     *
     * @param n the integer count, unchanged
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return one output per component, in the plain result order; an output may be unavailable
     */
    fun clsValuesPropagate(n: Int, values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): List<UncertainOutput> = JavaPhysStats.clsValuesPropagate(n, values, stdDevs, correlation)

    /**
     * Propagate input uncertainty through clsExpectedLimits, independent inputs.
     *
     * @param b the measured input; an exact number has standard deviation 0
     * @param cl the measured input; an exact number has standard deviation 0
     * @return one output per component, in the plain result order; an output may be unavailable
     */
    fun clsExpectedLimits(b: Measured, cl: Measured): List<UncertainOutput> = JavaPhysStats.clsExpectedLimits(b, cl)

    /**
     * Propagate input uncertainty through clsExpectedLimits with arrays and a correlation matrix.
     *
     * @param values the nominal values of the real inputs, in plain argument order
     * @param stdDevs the standard deviations, same length as values
     * @param correlation the square correlation matrix of the real inputs, or null for identity
     * @return one output per component, in the plain result order; an output may be unavailable
     */
    fun clsExpectedLimitsPropagate(values: DoubleArray, stdDevs: DoubleArray, correlation: Array<DoubleArray>? = null): List<UncertainOutput> = JavaPhysStats.clsExpectedLimitsPropagate(values, stdDevs, correlation)
}
