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
export type Interval = Readonly<{ mu_min: number; mu_max: number }>;

export interface Functions {
  asimovDiscoveryZ(s: number, b: number): number;
  asimovDiscoveryZUnc(s: number, b: number, sigmaB: number): number;
  asimovExclusionZ(s: number, b: number): number;
  normalSf(z: number): number;
  normalCdf(z: number): number;
  zFromP(p: number): number;
  pValueFromQ(q: number): PValue;
  pValueQTilde(q: number, muOverSigma: number): PValue;
  clsFromQ(q: number, qAsimov: number): number;
  expectedClsLimit(sigma: number, cl: number, nSigma: number): number;
  grossVitellsPGlobal(q: number, nRef: number, qRef: number): number;
  trialsFactor(q: number, nRef: number, qRef: number): number;
  sidakPGlobal(pLocal: number, trials: number): number;
  liMaZ(nOn: number, nOff: number, alpha: number): number;
  onoffProfileB(nOn: number, nOff: number, tau: number, s: number): number;
  onoffQ(nOn: number, nOff: number, tau: number, s: number): number;
  poissonPmf(n: number, mu: number): number;
  poissonCdf(n: number, mu: number): number;
  poissonSf(n: number, mu: number): number;
  clsValues(n: number, s: number, b: number): ClsValues;
  clsUpperLimit(n: number, b: number, cl: number): number;
  clsExpectedLimits(b: number, cl: number): ClsExpectedLimits;
  discoveryPValue(n: number, b: number): PValue;
  lrDiscoveryZ(n: number, b: number): number;
  discoveryCount(b: number, z: number): number;
  fcAcceptance(mu: number, b: number, cl: number): CountRange;
  fcInterval(n: number, b: number, cl: number, step: number, muMax: number): Interval;
  upperLimit(n: number, cl: number): number;
  lowerLimit(n: number, cl: number): number;
  centralInterval(n: number, cl: number): Interval;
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
