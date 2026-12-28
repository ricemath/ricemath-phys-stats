// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
// Run `python3 tools/gen_kotlin.py` after a change of the Java package.
package com.ricemath.physstats.kotlin

import com.ricemath.physstats.RatioLimits as JavaRatioLimits

/**
 * Ratio limits of two counts. Thin layer over the Java class.
 */
object RatioLimits {
    /**
     * Limits of the ratio of two counts, with the upper limit empty when it does not exist.
     *
     * @param a first count
     * @param b second count
     * @param exposureA exposure of the first count
     * @param exposureB exposure of the second count
     * @param cl confidence level
     * @param method 0 exact, 1 wilson, 2 bayes
     * @param priorA prior for the first count
     * @param priorB prior for the second count
     * @return the limits and their kind
     */
    fun count(a: Int, b: Int, exposureA: Double, exposureB: Double, cl: Double, method: Int = 0, priorA: Double = 0.5, priorB: Double = 0.5): Limits = JavaRatioLimits.count(a, b, exposureA, exposureB, cl, method, priorA, priorB)

    /**
     * Limits of the hardness ratio; both limits exist, so the kind is {@code ok}.
     *
     * @param hard hard count
     * @param soft soft count
     * @param exposureHard exposure of the hard count
     * @param exposureSoft exposure of the soft count
     * @param cl confidence level
     * @param method 0 exact, 1 wilson, 2 bayes
     * @param priorA prior for the hard count
     * @param priorB prior for the soft count
     * @return the limits and their kind
     */
    fun hardness(hard: Int, soft: Int, exposureHard: Double, exposureSoft: Double, cl: Double, method: Int = 0, priorA: Double = 0.5, priorB: Double = 0.5): Limits = JavaRatioLimits.hardness(hard, soft, exposureHard, exposureSoft, cl, method, priorA, priorB)
}
