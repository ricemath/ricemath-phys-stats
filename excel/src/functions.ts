import { badInput, call, engine, naError } from "./engine.ts";
import type { Cell } from "./engine.ts";
import type { RatioMethod } from "../../wasm/js/phys-stats.js";

/** Struct as a one-row array, in field order. */
const row = (v: object): number[][] => [Object.values(v).map(Number)];

/**
 * Median discovery significance of a signal over a known background.
 * @customfunction ASIMOV_DISCOVERY_Z
 * @param s Expected signal events, finite and at least 0.
 * @param b Expected background events, finite and above 0.
 * @returns Significance in Gaussian standard deviations.
 */
export const asimovDiscoveryZ = (s: number, b: number): number =>
  call(() => engine().f64.asimovDiscoveryZ(s, b));

/**
 * Median discovery significance with an uncertain background.
 * @customfunction ASIMOV_DISCOVERY_Z_UNC
 * @param s Expected signal events, finite and at least 0.
 * @param b Expected background events, finite and above 0.
 * @param sigmaB Absolute background uncertainty in events, finite and at least 0.
 * @returns Significance in Gaussian standard deviations.
 */
export const asimovDiscoveryZUnc = (s: number, b: number, sigmaB: number): number =>
  call(() => engine().f64.asimovDiscoveryZUnc(s, b, sigmaB));

/**
 * Median exclusion significance of a signal over a known background.
 * @customfunction ASIMOV_EXCLUSION_Z
 * @param s Expected signal events, finite and at least 0.
 * @param b Expected background events, finite and above 0.
 * @returns Significance in Gaussian standard deviations.
 */
export const asimovExclusionZ = (s: number, b: number): number =>
  call(() => engine().f64.asimovExclusionZ(s, b));

/**
 * Upper-tail probability of the standard normal distribution.
 * @customfunction NORMAL_SF
 * @param z Significance in standard deviations, any real value, not NaN.
 * @returns Probability, dimensionless, from 0 to 1.
 */
export const normalSf = (z: number): number => call(() => engine().f64.normalSf(z));

/**
 * Lower-tail probability of the standard normal distribution.
 * @customfunction NORMAL_CDF
 * @param z Significance in standard deviations, any real value, not NaN.
 * @returns Probability, dimensionless, from 0 to 1.
 */
export const normalCdf = (z: number): number => call(() => engine().f64.normalCdf(z));

/**
 * Significance of an upper-tail probability of the standard normal distribution.
 * @customfunction Z_FROM_P
 * @param p Upper-tail probability, dimensionless, above 0 and below 1.
 * @returns Significance in Gaussian standard deviations.
 */
export const zFromP = (p: number): number => call(() => engine().f64.zFromP(p));

/**
 * Asymptotic p-value and significance of a discovery test statistic.
 * @customfunction P_VALUE_FROM_Q
 * @param q Test statistic, dimensionless, finite and at least 0.
 * @returns One row: p (probability), z (standard deviations).
 */
export const pValueFromQ = (q: number): number[][] => call(() => row(engine().f64.pValueFromQ(q)));

/**
 * Asymptotic p-value and significance of the bounded test statistic.
 * @customfunction P_VALUE_Q_TILDE
 * @param q Test statistic, dimensionless, finite and at least 0.
 * @param muOverSigma Signal strength over its standard deviation, dimensionless, finite.
 * @returns One row: p (probability), z (standard deviations).
 */
export const pValueQTilde = (q: number, muOverSigma: number): number[][] =>
  call(() => row(engine().f64.pValueQTilde(q, muOverSigma)));

/**
 * Asymptotic CLs value from a test statistic and its Asimov value.
 * @customfunction CLS_FROM_Q
 * @param q Test statistic, dimensionless, finite and at least 0.
 * @param qAsimov Asimov test statistic, dimensionless, finite and at least 0.
 * @returns CLs, dimensionless, from 0 to 1.
 */
export const clsFromQ = (q: number, qAsimov: number): number =>
  call(() => engine().f64.clsFromQ(q, qAsimov));

/**
 * Expected asymptotic upper limit on the signal strength.
 * @customfunction EXPECTED_CLS_LIMIT
 * @param sigma Standard deviation of the signal strength, finite and above 0.
 * @param cl Confidence level, above 0 and below 1.
 * @param nSigma Band position in standard deviations, finite.
 * @returns Upper limit on the signal strength, same unit as sigma.
 */
export const expectedClsLimit = (sigma: number, cl: number, nSigma: number): number =>
  call(() => engine().f64.expectedClsLimit(sigma, cl, nSigma));

/**
 * Global p-value from a local test statistic and a reference upcrossing count.
 * @customfunction GROSS_VITELLS_P_GLOBAL
 * @param q Local test statistic, dimensionless, finite and at least 0.
 * @param nRef Mean upcrossings at the reference level, finite and at least 0.
 * @param qRef Reference level of the test statistic, finite and above 0.
 * @returns Global probability, dimensionless, from 0 to 1.
 */
export const grossVitellsPGlobal = (q: number, nRef: number, qRef: number): number =>
  call(() => engine().f64.grossVitellsPGlobal(q, nRef, qRef));

/**
 * Trials factor from a local test statistic and a reference upcrossing count.
 * @customfunction TRIALS_FACTOR
 * @param q Local test statistic, dimensionless, finite and at least 0.
 * @param nRef Mean upcrossings at the reference level, finite and at least 0.
 * @param qRef Reference level of the test statistic, finite and above 0.
 * @returns Trials factor, dimensionless, at least 1.
 */
export const trialsFactor = (q: number, nRef: number, qRef: number): number =>
  call(() => engine().f64.trialsFactor(q, nRef, qRef));

/**
 * Global p-value for independent trials by the Sidak correction.
 * @customfunction SIDAK_P_GLOBAL
 * @param pLocal Local probability, above 0 and at most 1.
 * @param trials Number of independent trials, finite and at least 1.
 * @returns Global probability, dimensionless, from 0 to 1.
 */
export const sidakPGlobal = (pLocal: number, trials: number): number =>
  call(() => engine().f64.sidakPGlobal(pLocal, trials));

/**
 * Li and Ma significance of an on-off counting measurement.
 * @customfunction LI_MA_Z
 * @param nOn Events in the on region, whole number, at least 0.
 * @param nOff Events in the off region, whole number, at least 0.
 * @param alpha Exposure ratio on over off, finite and above 0.
 * @returns Significance in Gaussian standard deviations.
 */
export const liMaZ = (nOn: number, nOff: number, alpha: number): number =>
  call(() => engine().f64.liMaZ(nOn, nOff, alpha));

/**
 * Background that maximises the on-off likelihood for a given signal.
 * @customfunction ONOFF_PROFILE_B
 * @param nOn Events in the on region, whole number, at least 0.
 * @param nOff Events in the off region, whole number, at least 0.
 * @param tau Off over on exposure ratio, finite and above 0.
 * @param s Signal events, finite and at least 0.
 * @returns Background, in events.
 */
export const onoffProfileB = (nOn: number, nOff: number, tau: number, s: number): number =>
  call(() => engine().f64.onoffProfileB(nOn, nOff, tau, s));

/**
 * Profile likelihood ratio statistic of an on-off measurement.
 * @customfunction ONOFF_Q
 * @param nOn Events in the on region, whole number, at least 0.
 * @param nOff Events in the off region, whole number, at least 0.
 * @param tau Off over on exposure ratio, finite and above 0.
 * @param s Signal events, finite and at least 0.
 * @returns Test statistic, dimensionless.
 */
export const onoffQ = (nOn: number, nOff: number, tau: number, s: number): number =>
  call(() => engine().f64.onoffQ(nOn, nOff, tau, s));

/**
 * Probability of exactly n events for a Poisson mean.
 * @customfunction POISSON_PMF
 * @param n Event count, whole number, at least 0.
 * @param mu Poisson mean in events, finite and at least 0.
 * @returns Probability, dimensionless, from 0 to 1.
 */
export const poissonPmf = (n: number, mu: number): number =>
  call(() => engine().f64.poissonPmf(n, mu));

/**
 * Probability of at most n events for a Poisson mean.
 * @customfunction POISSON_CDF
 * @param n Event count, whole number, at least 0.
 * @param mu Poisson mean in events, finite and at least 0.
 * @returns Probability, dimensionless, from 0 to 1.
 */
export const poissonCdf = (n: number, mu: number): number =>
  call(() => engine().f64.poissonCdf(n, mu));

/**
 * Probability of n or more events for a Poisson mean.
 * @customfunction POISSON_SF
 * @param n Event count, whole number, at least 0.
 * @param mu Poisson mean in events, finite and at least 0.
 * @returns Probability, dimensionless, from 0 to 1.
 */
export const poissonSf = (n: number, mu: number): number =>
  call(() => engine().f64.poissonSf(n, mu));

/**
 * CLs, CLs+b and CLb of a counting experiment.
 * @customfunction CLS_VALUES
 * @param n Observed events, whole number, at least 0.
 * @param s Signal events, finite and at least 0.
 * @param b Expected background events, finite and at least 0.
 * @returns One row: cls_sb, cls_b, cls (probabilities).
 */
export const clsValues = (n: number, s: number, b: number): number[][] =>
  call(() => row(engine().f64.clsValues(n, s, b)));

/**
 * CLs upper limit on the signal events of a counting experiment.
 * @customfunction CLS_UPPER_LIMIT
 * @param n Observed events, whole number, at least 0.
 * @param b Expected background events, finite and at least 0.
 * @param cl Confidence level, above 0 and below 1.
 * @returns Upper limit on the signal, in events.
 */
export const clsUpperLimit = (n: number, b: number, cl: number): number =>
  call(() => engine().f64.clsUpperLimit(n, b, cl));

/**
 * Expected CLs upper limits and their one and two sigma bands.
 * @customfunction CLS_EXPECTED_LIMITS
 * @param b Expected background events, finite and at least 0.
 * @param cl Confidence level, above 0 and below 1.
 * @returns One row: minus_2, minus_1, median, plus_1, plus_2 (events).
 */
export const clsExpectedLimits = (b: number, cl: number): number[][] =>
  call(() => row(engine().f64.clsExpectedLimits(b, cl)));

/**
 * P-value and significance of an observed count over a background.
 * @customfunction DISCOVERY_P_VALUE
 * @param n Observed events, whole number, at least 0.
 * @param b Expected background events, finite and above 0.
 * @returns One row: p (probability), z (standard deviations).
 */
export const discoveryPValue = (n: number, b: number): number[][] =>
  call(() => row(engine().f64.discoveryPValue(n, b)));

/**
 * Likelihood ratio significance of an observed count over a background.
 * @customfunction LR_DISCOVERY_Z
 * @param n Observed events, whole number, at least 0.
 * @param b Expected background events, finite and above 0.
 * @returns Significance in Gaussian standard deviations.
 */
export const lrDiscoveryZ = (n: number, b: number): number =>
  call(() => engine().f64.lrDiscoveryZ(n, b));

/**
 * Smallest count that reaches a significance over a background.
 * @customfunction DISCOVERY_COUNT
 * @param b Expected background events, finite and above 0.
 * @param z Required significance in standard deviations, finite.
 * @returns Count of events.
 */
export const discoveryCount = (b: number, z: number): number =>
  call(() => engine().f64.discoveryCount(b, z));

/**
 * Feldman-Cousins acceptance range of counts for a signal mean.
 * @customfunction FC_ACCEPTANCE
 * @param mu Signal mean in events, finite and at least 0.
 * @param b Expected background events, finite and at least 0.
 * @param cl Confidence level, above 0 and below 1.
 * @returns One row: n_min, n_max (counts).
 */
export const fcAcceptance = (mu: number, b: number, cl: number): number[][] =>
  call(() => row(engine().f64.fcAcceptance(mu, b, cl)));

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
export const fcInterval = (
  n: number,
  b: number,
  cl: number,
  step: number,
  muMax: number,
): number[][] => call(() => row(engine().f64.fcInterval(n, b, cl, step, muMax)));

/**
 * Classical Poisson upper limit on the mean.
 * @customfunction UPPER_LIMIT
 * @param n Observed events, whole number, at least 0.
 * @param cl Confidence level, above 0 and below 1.
 * @returns Upper limit on the mean, in events.
 */
export const upperLimit = (n: number, cl: number): number =>
  call(() => engine().f64.upperLimit(n, cl));

/**
 * Classical Poisson lower limit on the mean.
 * @customfunction LOWER_LIMIT
 * @param n Observed events, whole number, at least 0.
 * @param cl Confidence level, above 0 and below 1.
 * @returns Lower limit on the mean, in events.
 */
export const lowerLimit = (n: number, cl: number): number =>
  call(() => engine().f64.lowerLimit(n, cl));

/**
 * Central Poisson confidence interval on the mean.
 * @customfunction CENTRAL_INTERVAL
 * @param n Observed events, whole number, at least 0.
 * @param cl Confidence level, above 0 and below 1.
 * @returns One row: mu_min, mu_max (events).
 */
export const centralInterval = (n: number, cl: number): number[][] =>
  call(() => row(engine().f64.centralInterval(n, cl)));

/**
 * Regularized incomplete beta function, the cumulative distribution of the beta law.
 * @customfunction BETA_CDF
 * @param x Point, from 0 to 1.
 * @param a First shape, finite and above 0.
 * @param b Second shape, finite and above 0.
 * @returns Probability, dimensionless, from 0 to 1.
 */
export const betaCdf = (x: number, a: number, b: number): number =>
  call(() => engine().f64.betaCdf(x, a, b));

/**
 * Quantile of the beta law, the inverse of BETA_CDF.
 * @customfunction BETA_QUANTILE
 * @param p Probability, from 0 to 1.
 * @param a First shape, finite and above 0.
 * @param b Second shape, finite and above 0.
 * @returns Point from 0 to 1.
 */
export const betaQuantile = (p: number, a: number, b: number): number =>
  call(() => engine().f64.betaQuantile(p, a, b));

/**
 * Bayesian credible interval of a fraction from k successes in n trials.
 * @customfunction FRACTION_INTERVAL_BAYES
 * @param k Successes, whole number, at least 0 and at most n.
 * @param n Trials, whole number, at least 1.
 * @param cl Credibility level, above 0 and below 1.
 * @param priorA First shape of the beta prior, finite and above 0.
 * @param priorB Second shape of the beta prior, finite and above 0.
 * @returns One row: low, high (fractions from 0 to 1).
 */
export const fractionIntervalBayes = (
  k: number,
  n: number,
  cl: number,
  priorA: number,
  priorB: number,
): number[][] => call(() => row(engine().f64.fractionIntervalBayes(k, n, cl, priorA, priorB)));

/**
 * Median of the Bayesian posterior of a fraction.
 * @customfunction FRACTION_MEDIAN_BAYES
 * @param k Successes, whole number, at least 0 and at most n.
 * @param n Trials, whole number, at least 1.
 * @param priorA First shape of the beta prior, finite and above 0.
 * @param priorB Second shape of the beta prior, finite and above 0.
 * @returns Fraction from 0 to 1.
 */
export const fractionMedianBayes = (k: number, n: number, priorA: number, priorB: number): number =>
  call(() => engine().f64.fractionMedianBayes(k, n, priorA, priorB));

/**
 * Exact (Clopper-Pearson) confidence interval of a fraction.
 * @customfunction FRACTION_INTERVAL_EXACT
 * @param k Successes, whole number, at least 0 and at most n.
 * @param n Trials, whole number, at least 1.
 * @param cl Confidence level, above 0 and below 1.
 * @returns One row: low, high (fractions from 0 to 1).
 */
export const fractionIntervalExact = (k: number, n: number, cl: number): number[][] =>
  call(() => row(engine().f64.fractionIntervalExact(k, n, cl)));

/**
 * Wilson score confidence interval of a fraction.
 * @customfunction FRACTION_INTERVAL_WILSON
 * @param k Successes, whole number, at least 0 and at most n.
 * @param n Trials, whole number, at least 1.
 * @param cl Confidence level, above 0 and below 1.
 * @returns One row: low, high (fractions from 0 to 1).
 */
export const fractionIntervalWilson = (k: number, n: number, cl: number): number[][] =>
  call(() => row(engine().f64.fractionIntervalWilson(k, n, cl)));

/**
 * Binomial p-value of an on/off measurement.
 * @customfunction ONOFF_P_BI
 * @param nOn Events counted in the on region, whole number, at least 0.
 * @param nOff Events counted in the off region, whole number, at least 0.
 * @param tau Ratio of the off exposure to the on exposure, finite and above 0.
 * @returns Probability, dimensionless, from 0 to 1.
 */
export const onoffPBi = (nOn: number, nOff: number, tau: number): number =>
  call(() => engine().f64.onoffPBi(nOn, nOff, tau));

/**
 * Binomial significance of an on/off measurement.
 * @customfunction ONOFF_Z_BI
 * @param nOn Events counted in the on region, whole number, at least 1.
 * @param nOff Events counted in the off region, whole number, at least 0.
 * @param tau Ratio of the off exposure to the on exposure, finite and above 0.
 * @returns Significance in Gaussian standard deviations.
 */
export const onoffZBi = (nOn: number, nOff: number, tau: number): number =>
  call(() => engine().f64.onoffZBi(nOn, nOff, tau));

/**
 * Gaussian Feldman-Cousins acceptance range for a true mean.
 * @customfunction FC_GAUSS_ACCEPTANCE
 * @param m True mean in standard deviations, finite and at least 0.
 * @param cl Confidence level, above 0 and below 1.
 * @returns One row: lower, upper (standard deviations).
 */
export const fcGaussAcceptance = (m: number, cl: number): number[][] =>
  call(() => row(engine().f64.fcGaussAcceptance(m, cl)));

/**
 * Gaussian Feldman-Cousins interval of the true mean, standard deviation 1.
 * @customfunction FC_GAUSS_INTERVAL
 * @param x Measured value in standard deviations, finite.
 * @param cl Confidence level, above 0 and below 1.
 * @returns One row: lower, upper (standard deviations).
 */
export const fcGaussInterval = (x: number, cl: number): number[][] =>
  call(() => row(engine().f64.fcGaussInterval(x, cl)));

/**
 * Gaussian Feldman-Cousins interval of the true mean with a standard deviation.
 * @customfunction FC_GAUSS_INTERVAL_SIGMA
 * @param x Measured value, finite.
 * @param sigma Standard deviation of the measurement, finite and above 0.
 * @param cl Confidence level, above 0 and below 1.
 * @returns One row: lower, upper (unit of x).
 */
export const fcGaussIntervalSigma = (x: number, sigma: number, cl: number): number[][] =>
  call(() => row(engine().f64.fcGaussIntervalSigma(x, sigma, cl)));

/** The numbers of a range (a matrix of cells) as one list, row by row. */
const list = (cells: number[][]): number[] => cells.flat().map(Number);

/**
 * Cash statistic of binned counts against a model of expected counts.
 * @customfunction CASH
 * @param counts Observed counts of the bins, whole numbers of at least 0, in a range.
 * @param model Expected counts of the bins in a range of the same size, finite and at least 0.
 * @returns The statistic, dimensionless.
 */
export const cash = (counts: number[][], model: number[][]): number =>
  call(() => engine().f64.cash(list(counts), list(model)));

/**
 * C-statistic (Cash statistic with the saturated model removed) of binned counts.
 * @customfunction CSTAT
 * @param counts Observed counts of the bins, whole numbers of at least 0, in a range.
 * @param model Expected counts of the bins in a range of the same size, finite and at least 0.
 * @returns The statistic, dimensionless.
 */
export const cstat = (counts: number[][], model: number[][]): number =>
  call(() => engine().f64.cstat(list(counts), list(model)));

/**
 * Mean and variance of the C-statistic when the counts follow the model.
 * @customfunction CSTAT_EXPECTED
 * @param model Expected counts of the bins in a range, finite and above 0.
 * @returns One row: mean, variance.
 */
export const cstatExpected = (model: number[][]): number[][] =>
  call(() => row(engine().f64.cstatExpected(list(model))));

/**
 * W statistic of on-region and off-region counts with a free background.
 * @customfunction WSTAT
 * @param tau Ratio of the off-region exposure to the on-region exposure, finite and above 0.
 * @param onCounts Observed on-region counts, whole numbers of at least 0, in a range.
 * @param offCounts Observed off-region counts in a range of the same size, whole numbers of at least 0.
 * @param modelSignal Expected signal counts in a range of the same size, finite and at least 0.
 * @returns The statistic, dimensionless.
 */
export const wstat = (
  tau: number,
  onCounts: number[][],
  offCounts: number[][],
  modelSignal: number[][],
): number =>
  call(() => engine().f64.wstat(tau, list(onCounts), list(offCounts), list(modelSignal)));

// The method number of the ratio functions: 0 exact, 1 Wilson, 2 Bayes with the two priors.
const ratioMethod = (method: number, priorA: number, priorB: number): RatioMethod => {
  if (method === 0) return "exact";
  if (method === 1) return "wilson";
  if (method === 2) return { kind: "bayes", priorA, priorB };
  return badInput("method", "must be 0 (exact), 1 (Wilson) or 2 (Bayes)");
};

/**
 * Limits of the ratio of the rates of two counts. The upper limit that does not exist (b is 0 with method 0 or 1) is the Excel error #N/A, not a number.
 * @customfunction COUNT_RATIO_INTERVAL
 * @param a Counts of the first source, whole number from 0 to 1000000.
 * @param b Counts of the second source, whole number from 0 to 1000000; a + b is at least 1.
 * @param exposureA Exposure of the first source, finite and above 0.
 * @param exposureB Exposure of the second source, finite and above 0.
 * @param cl Central confidence level, above 0 and below 1.
 * @param method 0 for the exact interval, 1 for Wilson, 2 for Bayes.
 * @param priorA First Beta prior parameter for method 2, above 0 and at most 1000000; not used otherwise.
 * @param priorB Second Beta prior parameter for method 2, above 0 and at most 1000000; not used otherwise.
 * @returns One row: low, high (rate ratio; high is #N/A when it does not exist).
 */
export const countRatioInterval = (
  a: number,
  b: number,
  exposureA: number,
  exposureB: number,
  cl: number,
  method: number,
  priorA: number,
  priorB: number,
): Cell[][] =>
  call((): Cell[][] => {
    const r = engine().f64.countRatioInterval(
      a,
      b,
      exposureA,
      exposureB,
      cl,
      ratioMethod(method, priorA, priorB),
    );
    return [[r.low, r.high ?? naError("the upper limit does not exist")]];
  });

/**
 * Limits of the hardness ratio (Rh - Rs) / (Rh + Rs) of a hard and a soft count, inside -1 and 1.
 * @customfunction HARDNESS_RATIO_INTERVAL
 * @param hard Hard counts, whole number from 0 to 1000000.
 * @param soft Soft counts, whole number from 0 to 1000000; hard + soft is at least 1.
 * @param exposureHard Exposure of the hard band, finite and above 0.
 * @param exposureSoft Exposure of the soft band, finite and above 0.
 * @param cl Central confidence level, above 0 and below 1.
 * @param method 0 for the exact interval, 1 for Wilson, 2 for Bayes.
 * @param priorA First Beta prior parameter for method 2, above 0 and at most 1000000; not used otherwise.
 * @param priorB Second Beta prior parameter for method 2, above 0 and at most 1000000; not used otherwise.
 * @returns One row: low, high (from -1 to 1; high is 1 when the rate ratio has no upper limit).
 */
export const hardnessRatioInterval = (
  hard: number,
  soft: number,
  exposureHard: number,
  exposureSoft: number,
  cl: number,
  method: number,
  priorA: number,
  priorB: number,
): number[][] =>
  call(() =>
    row(
      engine().f64.hardnessRatioInterval(
        hard,
        soft,
        exposureHard,
        exposureSoft,
        cl,
        ratioMethod(method, priorA, priorB),
      ),
    ),
  );
