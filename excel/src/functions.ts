import { call, engine } from "./engine.ts";

/**
 * Median discovery significance of a signal over a known background.
 * @customfunction ASIMOV_DISCOVERY_Z
 * @param s Expected signal events, finite and at least 0.
 * @param b Expected background events, finite and above 0.
 * @returns Significance in Gaussian standard deviations.
 */
export function asimovDiscoveryZ(s: number, b: number): number {
  return call(() => engine().f64.asimovDiscoveryZ(s, b));
}

/**
 * Median discovery significance with an uncertain background.
 * @customfunction ASIMOV_DISCOVERY_Z_UNC
 * @param s Expected signal events, finite and at least 0.
 * @param b Expected background events, finite and above 0.
 * @param sigmaB Absolute background uncertainty in events, finite and at least 0.
 * @returns Significance in Gaussian standard deviations.
 */
export function asimovDiscoveryZUnc(s: number, b: number, sigmaB: number): number {
  return call(() => engine().f64.asimovDiscoveryZUnc(s, b, sigmaB));
}

/**
 * Median exclusion significance of a signal over a known background.
 * @customfunction ASIMOV_EXCLUSION_Z
 * @param s Expected signal events, finite and at least 0.
 * @param b Expected background events, finite and above 0.
 * @returns Significance in Gaussian standard deviations.
 */
export function asimovExclusionZ(s: number, b: number): number {
  return call(() => engine().f64.asimovExclusionZ(s, b));
}

/**
 * Upper-tail probability of the standard normal distribution.
 * @customfunction NORMAL_SF
 * @param z Significance in standard deviations, any real value, not NaN.
 * @returns Probability, dimensionless, from 0 to 1.
 */
export function normalSf(z: number): number {
  return call(() => engine().f64.normalSf(z));
}
