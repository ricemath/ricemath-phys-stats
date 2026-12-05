import { load } from "../../wasm/js/phys-stats.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";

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
