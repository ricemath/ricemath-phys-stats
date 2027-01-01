import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/phys-stats.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { hexBits, readFixture, readResults } from "./lib/fixtures.ts";

type Bound = (...args: number[]) => number | number[][];

function camel(name: string): string {
  return name.replace(/_([a-z0-9])/g, (_m, c: string): string => c.toUpperCase());
}

await test("every f64 result line replays through its custom function", async (): Promise<void> => {
  const wasmPath = process.env.RICEMATH_PHYS_STATS_WASM;
  const resultsPath = process.env.RICEMATH_PHYS_STATS_RESULTS;
  assert.ok(resultsPath, "RICEMATH_PHYS_STATS_RESULTS is not set");
  assert.ok(wasmPath, "RICEMATH_PHYS_STATS_WASM is not set");
  const wasm = await load(await readFile(wasmPath));
  setEngine(wasm);
  const bound = functions as unknown as Record<string, Bound | undefined>;

  // Excel cells cannot carry bigint inputs; explicit single precision is a separate API.
  // The scalar custom functions continue to cover every unsuffixed wrapper member.
  const members = Object.keys(wasm.f64).filter(
    (m) => m !== "call" && !/(F32|Ratio|I64)$/.test(m),
  );
  const missing = members.filter((m) => typeof bound[m] !== "function");
  assert.deepEqual(missing, [], `no custom function for: ${missing.join(", ")}`);

  // tests/fixtures/cases.tsv has no rows for these twelve functions (the fixtures are read-only
  // here), so their custom functions exist but no result line replays through them.
  const noFixture = new Set([
    "betaCdf",
    "betaQuantile",
    "fractionIntervalBayes",
    "fractionMedianBayes",
    "fractionIntervalExact",
    "fractionIntervalWilson",
    "cash",
    "cstat",
    "cstatExpected",
    "wstat",
    "countRatioInterval",
    "hardnessRatioInterval",
  ]);
  const rows = await readResults(resultsPath);
  const dir = new URL("../../tests/fixtures/", import.meta.url).pathname;
  const fixture = await readFixture(`${dir}cases.tsv`);
  assert.equal(fixture.length, 532, "cases.tsv rows");
  assert.equal((await readFixture(`${dir}cases_f32.tsv`)).length, 517, "cases_f32.tsv rows");
  assert.equal(rows.length, fixture.length, "f64 R lines against cases.tsv rows");

  const replayed = new Set<string>();
  let skipped = 0;
  for (const row of rows) {
    const name = wasm.functionNames[row.id];
    assert.ok(name !== undefined, `unknown function ${String(row.id)}`);
    const fn = bound[camel(name)];
    if (fn === undefined) {
      skipped += 1;
      continue;
    }
    replayed.add(name);
    const where = `${name} ${row.label}`;
    if (row.status !== 0) {
      const code = [1, 2].includes(row.status & 255) ? "#NUM!" : "#VALUE!";
      const field = row.field === "-" || code !== "#NUM!" ? "" : row.field;
      const check = (e: Error): boolean => e.message.startsWith(code) && e.message.includes(field);
      assert.throws(() => fn(...row.args), check, where);
      continue;
    }
    const result = fn(...row.args);
    const values = typeof result === "number" ? [result] : (result[0] ?? []);
    assert.deepEqual(values.map(hexBits), row.values.map(hexBits), where);
  }
  assert.equal(replayed.size, members.length - noFixture.size - 5, "functions replayed");
  console.log(`replayed ${String(rows.length - skipped)} lines, skipped ${String(skipped)}`);
});
