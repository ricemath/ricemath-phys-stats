// Hand-written declarations for phys-stats.js.

export declare const STATUS: Readonly<{ OK: 0; BAD_CALL: 100 }>;

export declare class PhysStatsError extends Error {
  constructor(status: number, code: string, input: string, reason: string);
  /** Full status returned by the call. */
  status: number;
  /** Status kind name. */
  code: string;
  /** Name of the offending input (detail field). */
  input: string;
  reason: string;
}

export type PValue = Readonly<{ p: number; z: number }>;
export type ClsValues = Readonly<{ cls_sb: number; cls_b: number; cls: number }>;
export type ClsExpectedLimits = Readonly<{
  minus_2: number;
  minus_1: number;
  median: number;
  plus_1: number;
  plus_2: number;
}>;
export type CountRange = Readonly<{ n_min: number; n_max: number }>;
export type CstatExpected = Readonly<{ mean: number; variance: number }>;
/** The method of the ratio functions: 'exact', 'wilson' or a Bayes prior. */
export type RatioMethod = 'exact' | 'wilson' | Readonly<{ kind: 'bayes'; priorA: number; priorB: number }>;
/** Limits of a ratio of rates; `high` is null when the upper limit does not exist. */
export type RatioInterval = Readonly<{ low: number; high: number | null }>;
/** Limits of the hardness ratio, from -1 to 1. */
export type HardnessInterval = Readonly<{ low: number; high: number }>;
export type FractionInterval = Readonly<{ low: number; high: number }>;
export type Interval = Readonly<{ mu_min: number; mu_max: number }>;
/** A lower and an upper end. */
export type Ends = Readonly<{ lower: number; upper: number }>;

/** A measured input: nominal value and standard deviation. */
export type MeasuredInput = { value: number; stdDev: number };
/** A plain number or a measured record. Counts accept only numbers. */
export type Input = number | MeasuredInput;
/** One output of a measured call. */
export type MeasuredOutput = Readonly<{
  value: number;
  stdDev: number;
  /** Partial derivatives in the order of the real inputs. */
  gradient: readonly number[];
  warnings: readonly string[];
}>;
type Extras = Readonly<{
  /** Warnings such as `near_limit: mu`; each is also passed to console.warn. */
  warnings: readonly string[];
  /** Output name to reason, for each output that is null. */
  unavailable: Readonly<Record<string, string>>;
}>;
export type Measured = MeasuredOutput & Extras;
export type MeasuredPValue = Readonly<{ p: MeasuredOutput | null; z: MeasuredOutput | null }> & Extras;
export type MeasuredClsValues = Readonly<{
  cls_sb: MeasuredOutput | null;
  cls_b: MeasuredOutput | null;
  cls: MeasuredOutput | null;
}> & Extras;
export type MeasuredClsExpectedLimits = Readonly<{
  minus_2: MeasuredOutput | null;
  minus_1: MeasuredOutput | null;
  median: MeasuredOutput | null;
  plus_1: MeasuredOutput | null;
  plus_2: MeasuredOutput | null;
}> & Extras;
export type MeasuredInterval = Readonly<{ mu_min: MeasuredOutput | null; mu_max: MeasuredOutput | null }> & Extras;

export interface Functions {
  asimovDiscoveryZ(s: number, b: number): number;
  asimovDiscoveryZ(s: Input, b: Input): Measured;
  asimovDiscoveryZUnc(s: number, b: number, sigmaB: number): number;
  asimovDiscoveryZUnc(s: Input, b: Input, sigmaB: Input): Measured;
  asimovExclusionZ(s: number, b: number): number;
  asimovExclusionZ(s: Input, b: Input): Measured;
  normalSf(z: number): number;
  normalSf(z: Input): Measured;
  normalCdf(z: number): number;
  normalCdf(z: Input): Measured;
  zFromP(p: number): number;
  zFromP(p: Input): Measured;
  pValueFromQ(q: number): PValue;
  pValueFromQ(q: Input): MeasuredPValue;
  pValueQTilde(q: number, muOverSigma: number): PValue;
  pValueQTilde(q: Input, muOverSigma: Input): MeasuredPValue;
  clsFromQ(q: number, qAsimov: number): number;
  clsFromQ(q: Input, qAsimov: Input): Measured;
  expectedClsLimit(sigma: number, cl: number, nSigma: number): number;
  expectedClsLimit(sigma: Input, cl: Input, nSigma: Input): Measured;
  grossVitellsPGlobal(q: number, nRef: number, qRef: number): number;
  grossVitellsPGlobal(q: Input, nRef: Input, qRef: Input): Measured;
  trialsFactor(q: number, nRef: number, qRef: number): number;
  trialsFactor(q: Input, nRef: Input, qRef: Input): Measured;
  sidakPGlobal(pLocal: number, trials: number): number;
  sidakPGlobal(pLocal: Input, trials: Input): Measured;
  liMaZ(nOn: number, nOff: number, alpha: number): number;
  liMaZ(nOn: number, nOff: number, alpha: Input): Measured;
  onoffProfileB(nOn: number, nOff: number, tau: number, s: number): number;
  onoffProfileB(nOn: number, nOff: number, tau: Input, s: Input): Measured;
  onoffQ(nOn: number, nOff: number, tau: number, s: number): number;
  onoffQ(nOn: number, nOff: number, tau: Input, s: Input): Measured;
  poissonPmf(n: number, mu: number): number;
  poissonPmf(n: number, mu: Input): Measured;
  poissonCdf(n: number, mu: number): number;
  poissonCdf(n: number, mu: Input): Measured;
  poissonSf(n: number, mu: number): number;
  poissonSf(n: number, mu: Input): Measured;
  clsValues(n: number, s: number, b: number): ClsValues;
  clsValues(n: number, s: Input, b: Input): MeasuredClsValues;
  clsUpperLimit(n: number, b: number, cl: number): number;
  clsUpperLimit(n: number, b: Input, cl: Input): Measured;
  clsExpectedLimits(b: number, cl: number): ClsExpectedLimits;
  clsExpectedLimits(b: Input, cl: Input): MeasuredClsExpectedLimits;
  discoveryPValue(n: number, b: number): PValue;
  discoveryPValue(n: number, b: Input): MeasuredPValue;
  lrDiscoveryZ(n: number, b: number): number;
  lrDiscoveryZ(n: number, b: Input): Measured;
  discoveryCount(b: number, z: number): number;
  fcAcceptance(mu: number, b: number, cl: number): CountRange;
  fcInterval(n: number, b: number, cl: number, step: number, muMax: number): Interval;
  fcInterval(n: number, b: Input, cl: Input, step: Input, muMax: Input): MeasuredInterval;
  upperLimit(n: number, cl: number): number;
  upperLimit(n: number, cl: Input): Measured;
  lowerLimit(n: number, cl: number): number;
  lowerLimit(n: number, cl: Input): Measured;
  centralInterval(n: number, cl: number): Interval;
  centralInterval(n: number, cl: Input): MeasuredInterval;
  betaCdf(x: number, a: number, b: number): number;
  betaQuantile(p: number, a: number, b: number): number;
  fractionIntervalBayes(k: number, n: number, cl: number, priorA: number, priorB: number): FractionInterval;
  fractionMedianBayes(k: number, n: number, priorA: number, priorB: number): number;
  fractionIntervalExact(k: number, n: number, cl: number): FractionInterval;
  fractionIntervalWilson(k: number, n: number, cl: number): FractionInterval;
  onoffPBi(nOn: number, nOff: number, tau: number): number;
  onoffZBi(nOn: number, nOff: number, tau: number): number;
  fcGaussAcceptance(m: number, cl: number): Ends;
  fcGaussInterval(x: number, cl: number): Ends;
  fcGaussIntervalSigma(x: number, sigma: number, cl: number): Ends;
  /** Limits of the ratio of the rates of two counts; `high` is null when it does not exist (b = 0 with exact or wilson). */
  countRatioInterval(a: number, b: number, exposureA: number, exposureB: number, cl: number, method: RatioMethod): RatioInterval;
  /** Limits of the hardness ratio, inside [-1, 1]; an absent upper rate limit gives high 1. */
  hardnessRatioInterval(hard: number, soft: number, exposureHard: number, exposureSoft: number, cl: number, method: RatioMethod): HardnessInterval;
  /** The Cash statistic of the counts against the model; the lists have the same length. */
  cash(counts: ArrayLike<number>, model: ArrayLike<number>): number;
  /** The C-statistic of the counts against the model; the lists have the same length. */
  cstat(counts: ArrayLike<number>, model: ArrayLike<number>): number;
  /** The mean and variance of the C-statistic when the counts follow the model. */
  cstatExpected(model: ArrayLike<number>): CstatExpected;
  /** The W statistic of on and off counts with a free background; the lists have the same length. */
  wstat(tau: number, onCounts: ArrayLike<number>, offCounts: ArrayLike<number>, modelSignal: ArrayLike<number>): number;
}

export interface Precision extends Functions {
  /** Call a function by its C name; returns the raw result list. */
  call(name: string, args: ArrayLike<number>): number[];
}

export interface PhysStats {
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly functionNames: readonly string[];
  readonly f64: Precision;
  readonly f32: Precision;
}

/** With no argument, loads the phys-stats.wasm file packaged next to phys-stats.js. */
export declare function load(
  source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module,
): Promise<PhysStats>;
