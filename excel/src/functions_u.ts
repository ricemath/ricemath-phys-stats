import { call, engine, naError, badInput } from "./engine.ts";
import type { Cell } from "./engine.ts";

/** A standard deviation cell: empty counts as 0. */
const sd = (x: number | null | undefined): number => (x === null || x === undefined ? 0 : x);

/** A measured input: the value with its standard deviation. */
const m = (value: number, std: number): { value: number; stdDev: number } => ({
  value,
  stdDev: sd(std),
});

/** A count is exact: its standard deviation cell must be empty or 0. */
const c = (name: string, value: number, std: number): number => {
  if (sd(std) !== 0) badInput(name, "std_dev of a count must be 0");
  return value;
};

type Out = {
  value: number;
  stdDev: number;
  warnings: readonly string[];
} | null;
const cells = (o: Out, reason = ""): Cell[] =>
  o === null
    ? [naError(reason), naError(reason), reason]
    : [o.value, o.stdDev, o.warnings.join("; ")];

/** One row: value, std_dev, note. */
const one = (o: Out): Cell[][] => [cells(o)];

/** One row for each output: value, std_dev, note. */
const many = (
  r: { unavailable: Readonly<Record<string, string>> } & Record<string, unknown>,
  names: readonly string[],
): Cell[][] =>
  names.map((name) => cells(r[name] as Out, r.unavailable[name] ?? "unavailable"));

/**
 * Median discovery significance of a signal over a known background. With a standard deviation for each input.
 * @customfunction ASIMOV_DISCOVERY_Z_U
 * @param s Expected signal events, finite and at least 0.
 * @param b Expected background events, finite and above 0.
 * @param sdS Standard deviation of s, same unit, at least 0; empty means 0.
 * @param sdB Standard deviation of b, same unit, at least 0; empty means 0.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning.
 */
export const asimovDiscoveryZU = (
  s: number,
  b: number,
  sdS: number,
  sdB: number,
): Cell[][] =>
  call(() =>
    one(
      engine().f64.asimovDiscoveryZ(
        m(s, sdS),
        m(b, sdB),
      ),
    ),
  );

/**
 * Median discovery significance with an uncertain background. With a standard deviation for each input.
 * @customfunction ASIMOV_DISCOVERY_Z_UNC_U
 * @param s Expected signal events, finite and at least 0.
 * @param b Expected background events, finite and above 0.
 * @param sigmaB Absolute background uncertainty in events, finite and at least 0.
 * @param sdS Standard deviation of s, same unit, at least 0; empty means 0.
 * @param sdB Standard deviation of b, same unit, at least 0; empty means 0.
 * @param sdSigmaB Standard deviation of sigmaB, same unit, at least 0; empty means 0.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning.
 */
export const asimovDiscoveryZUncU = (
  s: number,
  b: number,
  sigmaB: number,
  sdS: number,
  sdB: number,
  sdSigmaB: number,
): Cell[][] =>
  call(() =>
    one(
      engine().f64.asimovDiscoveryZUnc(
        m(s, sdS),
        m(b, sdB),
        m(sigmaB, sdSigmaB),
      ),
    ),
  );

/**
 * Median exclusion significance of a signal over a known background. With a standard deviation for each input.
 * @customfunction ASIMOV_EXCLUSION_Z_U
 * @param s Expected signal events, finite and at least 0.
 * @param b Expected background events, finite and above 0.
 * @param sdS Standard deviation of s, same unit, at least 0; empty means 0.
 * @param sdB Standard deviation of b, same unit, at least 0; empty means 0.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning.
 */
export const asimovExclusionZU = (
  s: number,
  b: number,
  sdS: number,
  sdB: number,
): Cell[][] =>
  call(() =>
    one(
      engine().f64.asimovExclusionZ(
        m(s, sdS),
        m(b, sdB),
      ),
    ),
  );

/**
 * Upper-tail probability of the standard normal distribution. With a standard deviation for each input.
 * @customfunction NORMAL_SF_U
 * @param z Significance in standard deviations, any real value, not NaN.
 * @param sdZ Standard deviation of z, same unit, at least 0; empty means 0.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning.
 */
export const normalSfU = (
  z: number,
  sdZ: number,
): Cell[][] =>
  call(() =>
    one(
      engine().f64.normalSf(
        m(z, sdZ),
      ),
    ),
  );

/**
 * Lower-tail probability of the standard normal distribution. With a standard deviation for each input.
 * @customfunction NORMAL_CDF_U
 * @param z Significance in standard deviations, any real value, not NaN.
 * @param sdZ Standard deviation of z, same unit, at least 0; empty means 0.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning.
 */
export const normalCdfU = (
  z: number,
  sdZ: number,
): Cell[][] =>
  call(() =>
    one(
      engine().f64.normalCdf(
        m(z, sdZ),
      ),
    ),
  );

/**
 * Significance of an upper-tail probability of the standard normal distribution. With a standard deviation for each input.
 * @customfunction Z_FROM_P_U
 * @param p Upper-tail probability, dimensionless, above 0 and below 1.
 * @param sdP Standard deviation of p, same unit, at least 0; empty means 0.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning.
 */
export const zFromPU = (
  p: number,
  sdP: number,
): Cell[][] =>
  call(() =>
    one(
      engine().f64.zFromP(
        m(p, sdP),
      ),
    ),
  );

/**
 * Asymptotic p-value and significance of a discovery test statistic. With a standard deviation for each input.
 * @customfunction P_VALUE_FROM_Q_U
 * @param q Test statistic, dimensionless, finite and at least 0.
 * @param sdQ Standard deviation of q, same unit, at least 0; empty means 0.
 * @returns One row for each output: value, std_dev, note. The note is empty or a near_limit warning.
 */
export const pValueFromQU = (
  q: number,
  sdQ: number,
): Cell[][] =>
  call(() =>
    many(
      engine().f64.pValueFromQ(
        m(q, sdQ),
      ),
      ["p","z"],
    ),
  );

/**
 * Asymptotic p-value and significance of the bounded test statistic. With a standard deviation for each input.
 * @customfunction P_VALUE_Q_TILDE_U
 * @param q Test statistic, dimensionless, finite and at least 0.
 * @param muOverSigma Signal strength over its standard deviation, dimensionless, finite.
 * @param sdQ Standard deviation of q, same unit, at least 0; empty means 0.
 * @param sdMuOverSigma Standard deviation of muOverSigma, same unit, at least 0; empty means 0.
 * @returns One row for each output: value, std_dev, note. The note is empty or a near_limit warning.
 */
export const pValueQTildeU = (
  q: number,
  muOverSigma: number,
  sdQ: number,
  sdMuOverSigma: number,
): Cell[][] =>
  call(() =>
    many(
      engine().f64.pValueQTilde(
        m(q, sdQ),
        m(muOverSigma, sdMuOverSigma),
      ),
      ["p","z"],
    ),
  );

/**
 * Asymptotic CLs value from a test statistic and its Asimov value. With a standard deviation for each input.
 * @customfunction CLS_FROM_Q_U
 * @param q Test statistic, dimensionless, finite and at least 0.
 * @param qAsimov Asimov test statistic, dimensionless, finite and at least 0.
 * @param sdQ Standard deviation of q, same unit, at least 0; empty means 0.
 * @param sdQAsimov Standard deviation of qAsimov, same unit, at least 0; empty means 0.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning.
 */
export const clsFromQU = (
  q: number,
  qAsimov: number,
  sdQ: number,
  sdQAsimov: number,
): Cell[][] =>
  call(() =>
    one(
      engine().f64.clsFromQ(
        m(q, sdQ),
        m(qAsimov, sdQAsimov),
      ),
    ),
  );

/**
 * Expected asymptotic upper limit on the signal strength. With a standard deviation for each input.
 * @customfunction EXPECTED_CLS_LIMIT_U
 * @param sigma Standard deviation of the signal strength, finite and above 0.
 * @param cl Confidence level, above 0 and below 1.
 * @param nSigma Band position in standard deviations, finite.
 * @param sdSigma Standard deviation of sigma, same unit, at least 0; empty means 0.
 * @param sdCl Standard deviation of cl, same unit, at least 0; empty means 0.
 * @param sdNSigma Standard deviation of nSigma, same unit, at least 0; empty means 0.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning.
 */
export const expectedClsLimitU = (
  sigma: number,
  cl: number,
  nSigma: number,
  sdSigma: number,
  sdCl: number,
  sdNSigma: number,
): Cell[][] =>
  call(() =>
    one(
      engine().f64.expectedClsLimit(
        m(sigma, sdSigma),
        m(cl, sdCl),
        m(nSigma, sdNSigma),
      ),
    ),
  );

/**
 * Global p-value from a local test statistic and a reference upcrossing count. With a standard deviation for each input.
 * @customfunction GROSS_VITELLS_P_GLOBAL_U
 * @param q Local test statistic, dimensionless, finite and at least 0.
 * @param nRef Mean upcrossings at the reference level, finite and at least 0.
 * @param qRef Reference level of the test statistic, finite and above 0.
 * @param sdQ Standard deviation of q, same unit, at least 0; empty means 0.
 * @param sdNRef Standard deviation of nRef, same unit, at least 0; empty means 0.
 * @param sdQRef Standard deviation of qRef, same unit, at least 0; empty means 0.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning.
 */
export const grossVitellsPGlobalU = (
  q: number,
  nRef: number,
  qRef: number,
  sdQ: number,
  sdNRef: number,
  sdQRef: number,
): Cell[][] =>
  call(() =>
    one(
      engine().f64.grossVitellsPGlobal(
        m(q, sdQ),
        m(nRef, sdNRef),
        m(qRef, sdQRef),
      ),
    ),
  );

/**
 * Trials factor from a local test statistic and a reference upcrossing count. With a standard deviation for each input.
 * @customfunction TRIALS_FACTOR_U
 * @param q Local test statistic, dimensionless, finite and at least 0.
 * @param nRef Mean upcrossings at the reference level, finite and at least 0.
 * @param qRef Reference level of the test statistic, finite and above 0.
 * @param sdQ Standard deviation of q, same unit, at least 0; empty means 0.
 * @param sdNRef Standard deviation of nRef, same unit, at least 0; empty means 0.
 * @param sdQRef Standard deviation of qRef, same unit, at least 0; empty means 0.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning.
 */
export const trialsFactorU = (
  q: number,
  nRef: number,
  qRef: number,
  sdQ: number,
  sdNRef: number,
  sdQRef: number,
): Cell[][] =>
  call(() =>
    one(
      engine().f64.trialsFactor(
        m(q, sdQ),
        m(nRef, sdNRef),
        m(qRef, sdQRef),
      ),
    ),
  );

/**
 * Global p-value for independent trials by the Sidak correction. With a standard deviation for each input.
 * @customfunction SIDAK_P_GLOBAL_U
 * @param pLocal Local probability, above 0 and at most 1.
 * @param trials Number of independent trials, finite and at least 1.
 * @param sdPLocal Standard deviation of pLocal, same unit, at least 0; empty means 0.
 * @param sdTrials Standard deviation of trials, same unit, at least 0; empty means 0.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning.
 */
export const sidakPGlobalU = (
  pLocal: number,
  trials: number,
  sdPLocal: number,
  sdTrials: number,
): Cell[][] =>
  call(() =>
    one(
      engine().f64.sidakPGlobal(
        m(pLocal, sdPLocal),
        m(trials, sdTrials),
      ),
    ),
  );

/**
 * Li and Ma significance of an on-off counting measurement. With a standard deviation for each input.
 * @customfunction LI_MA_Z_U
 * @param nOn Events in the on region, whole number, at least 0.
 * @param nOff Events in the off region, whole number, at least 0.
 * @param alpha Exposure ratio on over off, finite and above 0.
 * @param sdNOn Standard deviation of nOn, same unit, at least 0; empty means 0.
 * @param sdNOff Standard deviation of nOff, same unit, at least 0; empty means 0.
 * @param sdAlpha Standard deviation of alpha, same unit, at least 0; empty means 0.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning.
 */
export const liMaZU = (
  nOn: number,
  nOff: number,
  alpha: number,
  sdNOn: number,
  sdNOff: number,
  sdAlpha: number,
): Cell[][] =>
  call(() =>
    one(
      engine().f64.liMaZ(
        c("nOn", nOn, sdNOn),
        c("nOff", nOff, sdNOff),
        m(alpha, sdAlpha),
      ),
    ),
  );

/**
 * Background that maximises the on-off likelihood for a given signal. With a standard deviation for each input.
 * @customfunction ONOFF_PROFILE_B_U
 * @param nOn Events in the on region, whole number, at least 0.
 * @param nOff Events in the off region, whole number, at least 0.
 * @param tau Off over on exposure ratio, finite and above 0.
 * @param s Signal events, finite and at least 0.
 * @param sdNOn Standard deviation of nOn, same unit, at least 0; empty means 0.
 * @param sdNOff Standard deviation of nOff, same unit, at least 0; empty means 0.
 * @param sdTau Standard deviation of tau, same unit, at least 0; empty means 0.
 * @param sdS Standard deviation of s, same unit, at least 0; empty means 0.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning.
 */
export const onoffProfileBU = (
  nOn: number,
  nOff: number,
  tau: number,
  s: number,
  sdNOn: number,
  sdNOff: number,
  sdTau: number,
  sdS: number,
): Cell[][] =>
  call(() =>
    one(
      engine().f64.onoffProfileB(
        c("nOn", nOn, sdNOn),
        c("nOff", nOff, sdNOff),
        m(tau, sdTau),
        m(s, sdS),
      ),
    ),
  );

/**
 * Profile likelihood ratio statistic of an on-off measurement. With a standard deviation for each input.
 * @customfunction ONOFF_Q_U
 * @param nOn Events in the on region, whole number, at least 0.
 * @param nOff Events in the off region, whole number, at least 0.
 * @param tau Off over on exposure ratio, finite and above 0.
 * @param s Signal events, finite and at least 0.
 * @param sdNOn Standard deviation of nOn, same unit, at least 0; empty means 0.
 * @param sdNOff Standard deviation of nOff, same unit, at least 0; empty means 0.
 * @param sdTau Standard deviation of tau, same unit, at least 0; empty means 0.
 * @param sdS Standard deviation of s, same unit, at least 0; empty means 0.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning.
 */
export const onoffQU = (
  nOn: number,
  nOff: number,
  tau: number,
  s: number,
  sdNOn: number,
  sdNOff: number,
  sdTau: number,
  sdS: number,
): Cell[][] =>
  call(() =>
    one(
      engine().f64.onoffQ(
        c("nOn", nOn, sdNOn),
        c("nOff", nOff, sdNOff),
        m(tau, sdTau),
        m(s, sdS),
      ),
    ),
  );

/**
 * Probability of exactly n events for a Poisson mean. With a standard deviation for each input.
 * @customfunction POISSON_PMF_U
 * @param n Event count, whole number, at least 0.
 * @param mu Poisson mean in events, finite and at least 0.
 * @param sdN Standard deviation of n, same unit, at least 0; empty means 0.
 * @param sdMu Standard deviation of mu, same unit, at least 0; empty means 0.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning.
 */
export const poissonPmfU = (
  n: number,
  mu: number,
  sdN: number,
  sdMu: number,
): Cell[][] =>
  call(() =>
    one(
      engine().f64.poissonPmf(
        c("n", n, sdN),
        m(mu, sdMu),
      ),
    ),
  );

/**
 * Probability of at most n events for a Poisson mean. With a standard deviation for each input.
 * @customfunction POISSON_CDF_U
 * @param n Event count, whole number, at least 0.
 * @param mu Poisson mean in events, finite and at least 0.
 * @param sdN Standard deviation of n, same unit, at least 0; empty means 0.
 * @param sdMu Standard deviation of mu, same unit, at least 0; empty means 0.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning.
 */
export const poissonCdfU = (
  n: number,
  mu: number,
  sdN: number,
  sdMu: number,
): Cell[][] =>
  call(() =>
    one(
      engine().f64.poissonCdf(
        c("n", n, sdN),
        m(mu, sdMu),
      ),
    ),
  );

/**
 * Probability of n or more events for a Poisson mean. With a standard deviation for each input.
 * @customfunction POISSON_SF_U
 * @param n Event count, whole number, at least 0.
 * @param mu Poisson mean in events, finite and at least 0.
 * @param sdN Standard deviation of n, same unit, at least 0; empty means 0.
 * @param sdMu Standard deviation of mu, same unit, at least 0; empty means 0.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning.
 */
export const poissonSfU = (
  n: number,
  mu: number,
  sdN: number,
  sdMu: number,
): Cell[][] =>
  call(() =>
    one(
      engine().f64.poissonSf(
        c("n", n, sdN),
        m(mu, sdMu),
      ),
    ),
  );

/**
 * CLs, CLs+b and CLb of a counting experiment. With a standard deviation for each input.
 * @customfunction CLS_VALUES_U
 * @param n Observed events, whole number, at least 0.
 * @param s Signal events, finite and at least 0.
 * @param b Expected background events, finite and at least 0.
 * @param sdN Standard deviation of n, same unit, at least 0; empty means 0.
 * @param sdS Standard deviation of s, same unit, at least 0; empty means 0.
 * @param sdB Standard deviation of b, same unit, at least 0; empty means 0.
 * @returns One row for each output: value, std_dev, note. The note is empty or a near_limit warning.
 */
export const clsValuesU = (
  n: number,
  s: number,
  b: number,
  sdN: number,
  sdS: number,
  sdB: number,
): Cell[][] =>
  call(() =>
    many(
      engine().f64.clsValues(
        c("n", n, sdN),
        m(s, sdS),
        m(b, sdB),
      ),
      ["cls_sb","cls_b","cls"],
    ),
  );

/**
 * CLs upper limit on the signal events of a counting experiment. With a standard deviation for each input.
 * @customfunction CLS_UPPER_LIMIT_U
 * @param n Observed events, whole number, at least 0.
 * @param b Expected background events, finite and at least 0.
 * @param cl Confidence level, above 0 and below 1.
 * @param sdN Standard deviation of n, same unit, at least 0; empty means 0.
 * @param sdB Standard deviation of b, same unit, at least 0; empty means 0.
 * @param sdCl Standard deviation of cl, same unit, at least 0; empty means 0.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning.
 */
export const clsUpperLimitU = (
  n: number,
  b: number,
  cl: number,
  sdN: number,
  sdB: number,
  sdCl: number,
): Cell[][] =>
  call(() =>
    one(
      engine().f64.clsUpperLimit(
        c("n", n, sdN),
        m(b, sdB),
        m(cl, sdCl),
      ),
    ),
  );

/**
 * Expected CLs upper limits and their one and two sigma bands. With a standard deviation for each input.
 * @customfunction CLS_EXPECTED_LIMITS_U
 * @param b Expected background events, finite and at least 0.
 * @param cl Confidence level, above 0 and below 1.
 * @param sdB Standard deviation of b, same unit, at least 0; empty means 0.
 * @param sdCl Standard deviation of cl, same unit, at least 0; empty means 0.
 * @returns One row for each output: value, std_dev, note. The note is empty or a near_limit warning.
 */
export const clsExpectedLimitsU = (
  b: number,
  cl: number,
  sdB: number,
  sdCl: number,
): Cell[][] =>
  call(() =>
    many(
      engine().f64.clsExpectedLimits(
        m(b, sdB),
        m(cl, sdCl),
      ),
      ["minus_2","minus_1","median","plus_1","plus_2"],
    ),
  );

/**
 * P-value and significance of an observed count over a background. With a standard deviation for each input.
 * @customfunction DISCOVERY_P_VALUE_U
 * @param n Observed events, whole number, at least 0.
 * @param b Expected background events, finite and above 0.
 * @param sdN Standard deviation of n, same unit, at least 0; empty means 0.
 * @param sdB Standard deviation of b, same unit, at least 0; empty means 0.
 * @returns One row for each output: value, std_dev, note. The note is empty or a near_limit warning.
 */
export const discoveryPValueU = (
  n: number,
  b: number,
  sdN: number,
  sdB: number,
): Cell[][] =>
  call(() =>
    many(
      engine().f64.discoveryPValue(
        c("n", n, sdN),
        m(b, sdB),
      ),
      ["p","z"],
    ),
  );

/**
 * Likelihood ratio significance of an observed count over a background. With a standard deviation for each input.
 * @customfunction LR_DISCOVERY_Z_U
 * @param n Observed events, whole number, at least 0.
 * @param b Expected background events, finite and above 0.
 * @param sdN Standard deviation of n, same unit, at least 0; empty means 0.
 * @param sdB Standard deviation of b, same unit, at least 0; empty means 0.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning.
 */
export const lrDiscoveryZU = (
  n: number,
  b: number,
  sdN: number,
  sdB: number,
): Cell[][] =>
  call(() =>
    one(
      engine().f64.lrDiscoveryZ(
        c("n", n, sdN),
        m(b, sdB),
      ),
    ),
  );

/**
 * Feldman-Cousins confidence interval on the signal mean. With a standard deviation for each input.
 * @customfunction FC_INTERVAL_U
 * @param n Observed events, whole number, at least 0.
 * @param b Expected background events, finite and at least 0.
 * @param cl Confidence level, above 0 and below 1.
 * @param step Grid step of the signal mean in events, finite and above 0.
 * @param muMax Largest signal mean of the grid in events, finite and above 0.
 * @param sdN Standard deviation of n, same unit, at least 0; empty means 0.
 * @param sdB Standard deviation of b, same unit, at least 0; empty means 0.
 * @param sdCl Standard deviation of cl, same unit, at least 0; empty means 0.
 * @param sdStep Standard deviation of step, same unit, at least 0; empty means 0.
 * @param sdMuMax Standard deviation of muMax, same unit, at least 0; empty means 0.
 * @returns One row for each output: value, std_dev, note. The note is empty or a near_limit warning.
 */
export const fcIntervalU = (
  n: number,
  b: number,
  cl: number,
  step: number,
  muMax: number,
  sdN: number,
  sdB: number,
  sdCl: number,
  sdStep: number,
  sdMuMax: number,
): Cell[][] =>
  call(() =>
    many(
      engine().f64.fcInterval(
        c("n", n, sdN),
        m(b, sdB),
        m(cl, sdCl),
        m(step, sdStep),
        m(muMax, sdMuMax),
      ),
      ["mu_min","mu_max"],
    ),
  );

/**
 * Classical Poisson upper limit on the mean. With a standard deviation for each input.
 * @customfunction UPPER_LIMIT_U
 * @param n Observed events, whole number, at least 0.
 * @param cl Confidence level, above 0 and below 1.
 * @param sdN Standard deviation of n, same unit, at least 0; empty means 0.
 * @param sdCl Standard deviation of cl, same unit, at least 0; empty means 0.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning.
 */
export const upperLimitU = (
  n: number,
  cl: number,
  sdN: number,
  sdCl: number,
): Cell[][] =>
  call(() =>
    one(
      engine().f64.upperLimit(
        c("n", n, sdN),
        m(cl, sdCl),
      ),
    ),
  );

/**
 * Classical Poisson lower limit on the mean. With a standard deviation for each input.
 * @customfunction LOWER_LIMIT_U
 * @param n Observed events, whole number, at least 0.
 * @param cl Confidence level, above 0 and below 1.
 * @param sdN Standard deviation of n, same unit, at least 0; empty means 0.
 * @param sdCl Standard deviation of cl, same unit, at least 0; empty means 0.
 * @returns One row: value, std_dev, note. The note is empty or a near_limit warning.
 */
export const lowerLimitU = (
  n: number,
  cl: number,
  sdN: number,
  sdCl: number,
): Cell[][] =>
  call(() =>
    one(
      engine().f64.lowerLimit(
        c("n", n, sdN),
        m(cl, sdCl),
      ),
    ),
  );

/**
 * Central Poisson confidence interval on the mean. With a standard deviation for each input.
 * @customfunction CENTRAL_INTERVAL_U
 * @param n Observed events, whole number, at least 0.
 * @param cl Confidence level, above 0 and below 1.
 * @param sdN Standard deviation of n, same unit, at least 0; empty means 0.
 * @param sdCl Standard deviation of cl, same unit, at least 0; empty means 0.
 * @returns One row for each output: value, std_dev, note. The note is empty or a near_limit warning.
 */
export const centralIntervalU = (
  n: number,
  cl: number,
  sdN: number,
  sdCl: number,
): Cell[][] =>
  call(() =>
    many(
      engine().f64.centralInterval(
        c("n", n, sdN),
        m(cl, sdCl),
      ),
      ["mu_min","mu_max"],
    ),
  );
