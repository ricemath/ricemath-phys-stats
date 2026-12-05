import { PhysStatsError } from "../../wasm/js/phys-stats.js";
import type { PhysStats } from "../../wasm/js/phys-stats.js";

/** Excel error codes used by the custom functions. */
export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";

type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;

let current: PhysStats | undefined;
let makeError: ErrorFactory = (code, message): Error => new Error(`${code} ${message}`);

/** Set the loaded wasm wrapper. */
export function setEngine(value: PhysStats): void {
  current = value;
}

/** Return the loaded wasm wrapper; throw before `setEngine`. */
export function engine(): PhysStats {
  if (current === undefined) {
    throw new Error("engine is not set: call setEngine first");
  }
  return current;
}

/** Set the factory of Excel errors (the runtime passes `CustomFunctions.Error`). */
export function setErrorFactory(factory: ErrorFactory): void {
  makeError = factory;
}

/** Run a wrapper call and map a `PhysStatsError` to an Excel error. */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error) {
    if (error instanceof PhysStatsError) {
      if (error.code === "invalid_input" || error.code === "no_value") {
        throw makeError("#NUM!", `${error.input}: ${error.reason}`);
      }
      throw makeError("#VALUE!", error.message);
    }
    throw error;
  }
}
