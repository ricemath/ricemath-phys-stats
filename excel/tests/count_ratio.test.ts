// Given tests/data/count_ratio.tsv (read in place), when COUNT_RATIO_INTERVAL and
// HARDNESS_RATIO_INTERVAL run, then each matches the reference within 1e-9 (absolute plus
// relative), a limit that does not exist is the error #N/A and not a number, and an invalid
// input gives #NUM! that names the input.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/phys-stats.js";
import { setEngine } from "../src/engine.ts";
import { countRatioInterval, hardnessRatioInterval } from "../src/functions.ts";

const within = (got: number, want: number): boolean =>
  Math.abs(got - want) <= 1e-9 + 1e-9 * Math.abs(want);
const METHODS: Record<string, number> = { exact: 0, wilson: 1, bayes: 2 };

await test("Given each reference row, when replayed through the Excel functions, then the limits agree", async (): Promise<void> => {
  const wasmPath = process.env.RICEMATH_PHYS_STATS_WASM;
  assert.ok(wasmPath, "RICEMATH_PHYS_STATS_WASM is not set");
  setEngine(await load(await readFile(wasmPath)));
  const text = await readFile(new URL("../../tests/data/count_ratio.tsv", import.meta.url), "utf8");
  let rows = 0;
  let absent = 0;
  for (const line of text.split("\n")) {
    const [kind = "", args = "", values = ""] = line.split("\t");
    if (line.startsWith("#") || values === "") continue;
    const f = args.split("|");
    const [a = 0, b = 0, ea = 0, eb = 0, cl = 0] = f.slice(0, 5).map(Number);
    const method = METHODS[f[5] ?? ""] ?? -1;
    const priorA = Number(f[6] ?? 1);
    const priorB = Number(f[7] ?? 1);
    const [wantLow = "", wantHigh = ""] = values.split(" ");
    rows += 1;
    if (kind === "ratio") {
      const [cells = []] = countRatioInterval(a, b, ea, eb, cl, method, priorA, priorB);
      assert.ok(within(Number(cells[0]), Number(wantLow)), line);
      if (wantHigh === "none") {
        // The absent limit is an Excel error value, never a plain number.
        assert.ok(cells[1] instanceof Error, line);
        assert.ok(cells[1].message.startsWith("#N/A"), line);
        absent += 1;
      } else {
        assert.ok(within(Number(cells[1]), Number(wantHigh)), line);
      }
    } else {
      const [cells = []] = hardnessRatioInterval(a, b, ea, eb, cl, method, priorA, priorB);
      assert.ok(within(cells[0] ?? Number.NaN, Number(wantLow)), line);
      assert.ok(within(cells[1] ?? Number.NaN, Number(wantHigh)), line);
    }
  }
  assert.equal(rows, 42, "the reference rows were read");
  assert.ok(absent >= 1, "a row with an absent limit was replayed");
});

await test("Given an invalid input, when the functions run, then #NUM! names the input", async (): Promise<void> => {
  const named =
    (name: string) =>
    (e: Error): boolean =>
      e.message.startsWith("#NUM!") && e.message.includes(name);
  assert.throws(() => countRatioInterval(5, 2, 0, 1, 0.9, 0, 1, 1), named("exposure_a"));
  assert.throws(() => hardnessRatioInterval(5, 2, 1, 0, 0.9, 1, 1, 1), named("exposure_soft"));
  assert.throws(() => countRatioInterval(5, 2, 1, 1, 0.9, 7, 1, 1), named("method"));
  assert.throws(() => countRatioInterval(5, 2, 1, 1, 1.5, 0, 1, 1), named("cl"));
});
