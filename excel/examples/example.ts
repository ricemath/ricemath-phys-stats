import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/phys-stats.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("usage: node excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(path)));

function cell(formula: string, evaluate: () => number | number[][]): void {
  try {
    const value = evaluate();
    const text =
      typeof value === "number"
        ? value.toPrecision(12)
        : value
            .map((row: number[]): string =>
              row.map((n: number): string => n.toPrecision(12)).join(" | "),
            )
            .join("; ");
    console.log(`${formula} = ${text}`);
  } catch (error) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!/.test(error.message)) throw error;
    console.log(`${formula} = ${error.message}`);
  }
}

cell("=PHYSSTATS.NORMAL_SF(3)", (): number => functions.normalSf(3));
cell("=PHYSSTATS.ASIMOV_DISCOVERY_Z(10,100)", (): number => functions.asimovDiscoveryZ(10, 100));
cell("=PHYSSTATS.POISSON_PMF(10,3.2)", (): number => functions.poissonPmf(10, 3.2));
cell("=PHYSSTATS.DISCOVERY_P_VALUE(10,3.2)", (): number[][] => functions.discoveryPValue(10, 3.2));
cell("=PHYSSTATS.SIDAK_P_GLOBAL(0.01,5)", (): number => functions.sidakPGlobal(0.01, 5));
cell("=PHYSSTATS.ASIMOV_DISCOVERY_Z(1,0)", (): number => functions.asimovDiscoveryZ(1, 0));
cell("=PHYSSTATS.POISSON_PMF(1.5,3.2)", (): number => functions.poissonPmf(1.5, 3.2));
