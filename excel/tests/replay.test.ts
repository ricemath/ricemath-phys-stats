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
  assert.ok(resultsPath !== undefined && resultsPath !== "", "RICEMATH_PHYS_STATS_RESULTS is not set");
  assert.ok(wasmPath !== undefined && wasmPath !== "", "RICEMATH_PHYS_STATS_WASM is not set");
  const wasm = await load(await readFile(wasmPath));
  setEngine(wasm);
  const bound = functions as unknown as Record<string, Bound | undefined>;

  const members = Object.keys(wasm.f64).filter((m) => m !== "call");
  const missing = members.filter((m) => typeof bound[m] !== "function");
  assert.deepEqual(missing, [], `wrapper members without a custom function: ${missing.join(", ")}`);

  const rows = await readResults(resultsPath);
  const fixture = await readFixture(new URL("../../tests/fixtures/cases.tsv", import.meta.url).pathname);
  const f32 = await readFixture(new URL("../../tests/fixtures/cases_f32.tsv", import.meta.url).pathname);
  assert.equal(fixture.length, 532, "cases.tsv rows");
  assert.equal(f32.length, 517, "cases_f32.tsv rows");
  assert.equal(rows.length, fixture.length, "f64 R lines against cases.tsv rows");

  const replayed = new Set<string>();
  let skipped = 0;
  for (const row of rows) {
    const name = wasm.functionNames[row.id];
    assert.ok(name !== undefined, `unknown function ${row.id}`);
    const fn = bound[camel(name)];
    if (fn === undefined) {
      skipped += 1;
      continue;
    }
    replayed.add(name);
    const where = `${name} ${row.label}`;
    if (row.status !== 0) {
      const code = (row.status & 255) === 1 || (row.status & 255) === 2 ? "#NUM!" : "#VALUE!";
      assert.throws(() => fn(...row.args), new RegExp(code.replace("!", "\\!")), where);
      if (row.field !== "-" && code === "#NUM!") {
        assert.throws(() => fn(...row.args), (e: Error) => e.message.includes(row.field), where);
      }
      continue;
    }
    const result = fn(...row.args);
    const values = typeof result === "number" ? [result] : (result[0] ?? []);
    assert.deepEqual(values.map(hexBits), row.values.map(hexBits), where);
  }
  assert.equal(skipped, 0, `${skipped} lines of functions not bound yet`);
  assert.equal(replayed.size, members.length, "functions replayed");
  console.log(`replayed ${rows.length - skipped} lines, skipped ${skipped}`);
});
