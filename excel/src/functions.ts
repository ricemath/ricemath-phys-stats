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

/**
 * Lower-tail probability of the standard normal distribution.
 * @customfunction NORMAL_CDF
 * @param z Significance in standard deviations, any real value, not NaN.
 * @returns Probability, dimensionless, from 0 to 1.
 */
export function normalCdf(z: number): number {
  return call(() => engine().f64.normalCdf(z));
}

/**
 * Significance of an upper-tail probability of the standard normal distribution.
 * @customfunction Z_FROM_P
 * @param p Upper-tail probability, dimensionless, above 0 and below 1.
 * @returns Significance in Gaussian standard deviations.
 */
export function zFromP(p: number): number {
  return call(() => engine().f64.zFromP(p));
}

/**
 * Asymptotic p-value and significance of a discovery test statistic.
 * @customfunction P_VALUE_FROM_Q
 * @param q Test statistic, dimensionless, finite and at least 0.
 * @returns One row: p (probability), z (standard deviations).
 */
export function pValueFromQ(q: number): number[][] {
  return call(() => {
    const v = engine().f64.pValueFromQ(q);
    return [[v.p, v.z]];
  });
}

/**
 * Asymptotic p-value and significance of the bounded test statistic.
 * @customfunction P_VALUE_Q_TILDE
 * @param q Test statistic, dimensionless, finite and at least 0.
 * @param muOverSigma Signal strength over its standard deviation, dimensionless, finite.
 * @returns One row: p (probability), z (standard deviations).
 */
export function pValueQTilde(q: number, muOverSigma: number): number[][] {
  return call(() => {
    const v = engine().f64.pValueQTilde(q, muOverSigma);
    return [[v.p, v.z]];
  });
}

/**
 * Asymptotic CLs value from a test statistic and its Asimov value.
 * @customfunction CLS_FROM_Q
 * @param q Test statistic, dimensionless, finite and at least 0.
 * @param qAsimov Asimov test statistic, dimensionless, finite and at least 0.
 * @returns CLs, dimensionless, from 0 to 1.
 */
export function clsFromQ(q: number, qAsimov: number): number {
  return call(() => engine().f64.clsFromQ(q, qAsimov));
}

/**
 * Expected asymptotic upper limit on the signal strength.
 * @customfunction EXPECTED_CLS_LIMIT
 * @param sigma Standard deviation of the signal strength, finite and above 0.
 * @param cl Confidence level, above 0 and below 1.
 * @param nSigma Band position in standard deviations, finite.
 * @returns Upper limit on the signal strength, same unit as sigma.
 */
export function expectedClsLimit(sigma: number, cl: number, nSigma: number): number {
  return call(() => engine().f64.expectedClsLimit(sigma, cl, nSigma));
}

/**
 * Global p-value from a local test statistic and a reference upcrossing count.
 * @customfunction GROSS_VITELLS_P_GLOBAL
 * @param q Local test statistic, dimensionless, finite and at least 0.
 * @param nRef Mean upcrossings at the reference level, finite and at least 0.
 * @param qRef Reference level of the test statistic, finite and above 0.
 * @returns Global probability, dimensionless, from 0 to 1.
 */
export function grossVitellsPGlobal(q: number, nRef: number, qRef: number): number {
  return call(() => engine().f64.grossVitellsPGlobal(q, nRef, qRef));
}

/**
 * Trials factor from a local test statistic and a reference upcrossing count.
 * @customfunction TRIALS_FACTOR
 * @param q Local test statistic, dimensionless, finite and at least 0.
 * @param nRef Mean upcrossings at the reference level, finite and at least 0.
 * @param qRef Reference level of the test statistic, finite and above 0.
 * @returns Trials factor, dimensionless, at least 1.
 */
export function trialsFactor(q: number, nRef: number, qRef: number): number {
  return call(() => engine().f64.trialsFactor(q, nRef, qRef));
}

/**
 * Global p-value for independent trials by the Sidak correction.
 * @customfunction SIDAK_P_GLOBAL
 * @param pLocal Local probability, above 0 and at most 1.
 * @param trials Number of independent trials, finite and at least 1.
 * @returns Global probability, dimensionless, from 0 to 1.
 */
export function sidakPGlobal(pLocal: number, trials: number): number {
  return call(() => engine().f64.sidakPGlobal(pLocal, trials));
}

/**
 * Li and Ma significance of an on-off counting measurement.
 * @customfunction LI_MA_Z
 * @param nOn Events in the on region, whole number, at least 0.
 * @param nOff Events in the off region, whole number, at least 0.
 * @param alpha Exposure ratio on over off, finite and above 0.
 * @returns Significance in Gaussian standard deviations.
 */
export function liMaZ(nOn: number, nOff: number, alpha: number): number {
  return call(() => engine().f64.liMaZ(nOn, nOff, alpha));
}

/**
 * Background that maximises the on-off likelihood for a given signal.
 * @customfunction ONOFF_PROFILE_B
 * @param nOn Events in the on region, whole number, at least 0.
 * @param nOff Events in the off region, whole number, at least 0.
 * @param tau Off over on exposure ratio, finite and above 0.
 * @param s Signal events, finite and at least 0.
 * @returns Background, in events.
 */
export function onoffProfileB(nOn: number, nOff: number, tau: number, s: number): number {
  return call(() => engine().f64.onoffProfileB(nOn, nOff, tau, s));
}

/**
 * Profile likelihood ratio statistic of an on-off measurement.
 * @customfunction ONOFF_Q
 * @param nOn Events in the on region, whole number, at least 0.
 * @param nOff Events in the off region, whole number, at least 0.
 * @param tau Off over on exposure ratio, finite and above 0.
 * @param s Signal events, finite and at least 0.
 * @returns Test statistic, dimensionless.
 */
export function onoffQ(nOn: number, nOff: number, tau: number, s: number): number {
  return call(() => engine().f64.onoffQ(nOn, nOff, tau, s));
}

/**
 * Probability of exactly n events for a Poisson mean.
 * @customfunction POISSON_PMF
 * @param n Event count, whole number, at least 0.
 * @param mu Poisson mean in events, finite and at least 0.
 * @returns Probability, dimensionless, from 0 to 1.
 */
export function poissonPmf(n: number, mu: number): number {
  return call(() => engine().f64.poissonPmf(n, mu));
}

/**
 * Probability of at most n events for a Poisson mean.
 * @customfunction POISSON_CDF
 * @param n Event count, whole number, at least 0.
 * @param mu Poisson mean in events, finite and at least 0.
 * @returns Probability, dimensionless, from 0 to 1.
 */
export function poissonCdf(n: number, mu: number): number {
  return call(() => engine().f64.poissonCdf(n, mu));
}

/**
 * Probability of more than n events for a Poisson mean.
 * @customfunction POISSON_SF
 * @param n Event count, whole number, at least 0.
 * @param mu Poisson mean in events, finite and at least 0.
 * @returns Probability, dimensionless, from 0 to 1.
 */
export function poissonSf(n: number, mu: number): number {
  return call(() => engine().f64.poissonSf(n, mu));
}

/**
 * CLs, CLs+b and CLb of a counting experiment.
 * @customfunction CLS_VALUES
 * @param n Observed events, whole number, at least 0.
 * @param s Signal events, finite and at least 0.
 * @param b Expected background events, finite and at least 0.
 * @returns One row: cls_sb, cls_b, cls (probabilities).
 */
export function clsValues(n: number, s: number, b: number): number[][] {
  return call(() => {
    const v = engine().f64.clsValues(n, s, b);
    return [[v.cls_sb, v.cls_b, v.cls]];
  });
}

/**
 * CLs upper limit on the signal events of a counting experiment.
 * @customfunction CLS_UPPER_LIMIT
 * @param n Observed events, whole number, at least 0.
 * @param b Expected background events, finite and at least 0.
 * @param cl Confidence level, above 0 and below 1.
 * @returns Upper limit on the signal, in events.
 */
export function clsUpperLimit(n: number, b: number, cl: number): number {
  return call(() => engine().f64.clsUpperLimit(n, b, cl));
}

/**
 * Expected CLs upper limits and their one and two sigma bands.
 * @customfunction CLS_EXPECTED_LIMITS
 * @param b Expected background events, finite and at least 0.
 * @param cl Confidence level, above 0 and below 1.
 * @returns One row: minus_2, minus_1, median, plus_1, plus_2 (events).
 */
export function clsExpectedLimits(b: number, cl: number): number[][] {
  return call(() => {
    const v = engine().f64.clsExpectedLimits(b, cl);
    return [[v.minus_2, v.minus_1, v.median, v.plus_1, v.plus_2]];
  });
}

/**
 * P-value and significance of an observed count over a background.
 * @customfunction DISCOVERY_P_VALUE
 * @param n Observed events, whole number, at least 0.
 * @param b Expected background events, finite and above 0.
 * @returns One row: p (probability), z (standard deviations).
 */
export function discoveryPValue(n: number, b: number): number[][] {
  return call(() => {
    const v = engine().f64.discoveryPValue(n, b);
    return [[v.p, v.z]];
  });
}

/**
 * Likelihood ratio significance of an observed count over a background.
 * @customfunction LR_DISCOVERY_Z
 * @param n Observed events, whole number, at least 0.
 * @param b Expected background events, finite and above 0.
 * @returns Significance in Gaussian standard deviations.
 */
export function lrDiscoveryZ(n: number, b: number): number {
  return call(() => engine().f64.lrDiscoveryZ(n, b));
}

/**
 * Smallest count that reaches a significance over a background.
 * @customfunction DISCOVERY_COUNT
 * @param b Expected background events, finite and above 0.
 * @param z Required significance in standard deviations, finite.
 * @returns Count of events.
 */
export function discoveryCount(b: number, z: number): number {
  return call(() => engine().f64.discoveryCount(b, z));
}

/**
 * Feldman-Cousins acceptance range of counts for a signal mean.
 * @customfunction FC_ACCEPTANCE
 * @param mu Signal mean in events, finite and at least 0.
 * @param b Expected background events, finite and at least 0.
 * @param cl Confidence level, above 0 and below 1.
 * @returns One row: n_min, n_max (counts).
 */
export function fcAcceptance(mu: number, b: number, cl: number): number[][] {
  return call(() => {
    const v = engine().f64.fcAcceptance(mu, b, cl);
    return [[v.n_min, v.n_max]];
  });
}

/**
 * Feldman-Cousins confidence interval on the signal mean.
 * @customfunction FC_INTERVAL
 * @param n Observed events, whole number, at least 0.
 * @param b Expected background events, finite and at least 0.
 * @param cl Confidence level, above 0 and below 1.
 * @param step Grid step of the signal mean in events, finite and above 0.
 * @param muMax Largest signal mean of the grid in events, finite and above 0.
 * @returns One row: mu_min, mu_max (events).
 */
export function fcInterval(
  n: number,
  b: number,
  cl: number,
  step: number,
  muMax: number,
): number[][] {
  return call(() => {
    const v = engine().f64.fcInterval(n, b, cl, step, muMax);
    return [[v.mu_min, v.mu_max]];
  });
}

/**
 * Classical Poisson upper limit on the mean.
 * @customfunction UPPER_LIMIT
 * @param n Observed events, whole number, at least 0.
 * @param cl Confidence level, above 0 and below 1.
 * @returns Upper limit on the mean, in events.
 */
export function upperLimit(n: number, cl: number): number {
  return call(() => engine().f64.upperLimit(n, cl));
}

/**
 * Classical Poisson lower limit on the mean.
 * @customfunction LOWER_LIMIT
 * @param n Observed events, whole number, at least 0.
 * @param cl Confidence level, above 0 and below 1.
 * @returns Lower limit on the mean, in events.
 */
export function lowerLimit(n: number, cl: number): number {
  return call(() => engine().f64.lowerLimit(n, cl));
}

/**
 * Central Poisson confidence interval on the mean.
 * @customfunction CENTRAL_INTERVAL
 * @param n Observed events, whole number, at least 0.
 * @param cl Confidence level, above 0 and below 1.
 * @returns One row: mu_min, mu_max (events).
 */
export function centralInterval(n: number, cl: number): number[][] {
  return call(() => {
    const v = engine().f64.centralInterval(n, cl);
    return [[v.mu_min, v.mu_max]];
  });
}
