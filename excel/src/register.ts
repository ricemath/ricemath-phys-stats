import { load } from "../../wasm/js/phys-stats.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";
import * as functionsU from "./functions_u.ts";
declare const Office: { onReady(callback: () => void): void };
declare const CustomFunctions: {
  associate(id: string, fn: object): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
export const registrations = {
  ASIMOV_DISCOVERY_Z: functions.asimovDiscoveryZ,
  ASIMOV_DISCOVERY_Z_UNC: functions.asimovDiscoveryZUnc,
  ASIMOV_EXCLUSION_Z: functions.asimovExclusionZ,
  NORMAL_SF: functions.normalSf,
  NORMAL_CDF: functions.normalCdf,
  Z_FROM_P: functions.zFromP,
  P_VALUE_FROM_Q: functions.pValueFromQ,
  P_VALUE_Q_TILDE: functions.pValueQTilde,
  CLS_FROM_Q: functions.clsFromQ,
  EXPECTED_CLS_LIMIT: functions.expectedClsLimit,
  GROSS_VITELLS_P_GLOBAL: functions.grossVitellsPGlobal,
  TRIALS_FACTOR: functions.trialsFactor,
  SIDAK_P_GLOBAL: functions.sidakPGlobal,
  LI_MA_Z: functions.liMaZ,
  ONOFF_PROFILE_B: functions.onoffProfileB,
  ONOFF_Q: functions.onoffQ,
  POISSON_PMF: functions.poissonPmf,
  POISSON_CDF: functions.poissonCdf,
  POISSON_SF: functions.poissonSf,
  CLS_VALUES: functions.clsValues,
  CLS_UPPER_LIMIT: functions.clsUpperLimit,
  CLS_EXPECTED_LIMITS: functions.clsExpectedLimits,
  DISCOVERY_P_VALUE: functions.discoveryPValue,
  LR_DISCOVERY_Z: functions.lrDiscoveryZ,
  DISCOVERY_COUNT: functions.discoveryCount,
  FC_ACCEPTANCE: functions.fcAcceptance,
  FC_INTERVAL: functions.fcInterval,
  UPPER_LIMIT: functions.upperLimit,
  LOWER_LIMIT: functions.lowerLimit,
  CENTRAL_INTERVAL: functions.centralInterval,
  BETA_CDF: functions.betaCdf,
  BETA_QUANTILE: functions.betaQuantile,
  FRACTION_INTERVAL_BAYES: functions.fractionIntervalBayes,
  FRACTION_MEDIAN_BAYES: functions.fractionMedianBayes,
  FRACTION_INTERVAL_EXACT: functions.fractionIntervalExact,
  FRACTION_INTERVAL_WILSON: functions.fractionIntervalWilson,
  ONOFF_P_BI: functions.onoffPBi,
  ONOFF_Z_BI: functions.onoffZBi,
  FC_GAUSS_ACCEPTANCE: functions.fcGaussAcceptance,
  FC_GAUSS_INTERVAL: functions.fcGaussInterval,
  FC_GAUSS_INTERVAL_SIGMA: functions.fcGaussIntervalSigma,
  CASH: functions.cash,
  CSTAT: functions.cstat,
  CSTAT_EXPECTED: functions.cstatExpected,
  WSTAT: functions.wstat,
  COUNT_RATIO_INTERVAL: functions.countRatioInterval,
  HARDNESS_RATIO_INTERVAL: functions.hardnessRatioInterval,
  ASIMOV_DISCOVERY_Z_U: functionsU.asimovDiscoveryZU,
  ASIMOV_DISCOVERY_Z_UNC_U: functionsU.asimovDiscoveryZUncU,
  ASIMOV_EXCLUSION_Z_U: functionsU.asimovExclusionZU,
  NORMAL_SF_U: functionsU.normalSfU,
  NORMAL_CDF_U: functionsU.normalCdfU,
  Z_FROM_P_U: functionsU.zFromPU,
  P_VALUE_FROM_Q_U: functionsU.pValueFromQU,
  P_VALUE_Q_TILDE_U: functionsU.pValueQTildeU,
  CLS_FROM_Q_U: functionsU.clsFromQU,
  EXPECTED_CLS_LIMIT_U: functionsU.expectedClsLimitU,
  GROSS_VITELLS_P_GLOBAL_U: functionsU.grossVitellsPGlobalU,
  TRIALS_FACTOR_U: functionsU.trialsFactorU,
  SIDAK_P_GLOBAL_U: functionsU.sidakPGlobalU,
  LI_MA_Z_U: functionsU.liMaZU,
  ONOFF_PROFILE_B_U: functionsU.onoffProfileBU,
  ONOFF_Q_U: functionsU.onoffQU,
  POISSON_PMF_U: functionsU.poissonPmfU,
  POISSON_CDF_U: functionsU.poissonCdfU,
  POISSON_SF_U: functionsU.poissonSfU,
  CLS_VALUES_U: functionsU.clsValuesU,
  CLS_UPPER_LIMIT_U: functionsU.clsUpperLimitU,
  CLS_EXPECTED_LIMITS_U: functionsU.clsExpectedLimitsU,
  DISCOVERY_P_VALUE_U: functionsU.discoveryPValueU,
  LR_DISCOVERY_Z_U: functionsU.lrDiscoveryZU,
  FC_INTERVAL_U: functionsU.fcIntervalU,
  UPPER_LIMIT_U: functionsU.upperLimitU,
  LOWER_LIMIT_U: functionsU.lowerLimitU,
  CENTRAL_INTERVAL_U: functionsU.centralIntervalU,
};
Office.onReady((): void => {
  void initialize();
});
async function initialize(): Promise<void> {
  try {
    const response = await fetch(new URL("./ricemath_phys_stats_wasm.wasm", import.meta.url));
    if (!response.ok) throw new Error(`wasm fetch failed: ${String(response.status)}`);
    setEngine(await load(await response.arrayBuffer()));
    const codes = CustomFunctions.ErrorCode;
    setErrorFactory((code, message): Error => {
      const mapped = {
        "#NUM!": codes.invalidNumber,
        "#N/A": codes.notAvailable,
        "#VALUE!": codes.invalidValue,
      };
      return new CustomFunctions.Error(mapped[code], message);
    });
    for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
  } catch (error) {
    console.error("PHYSSTATS initialization failed", error);
  }
}
