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

const within = (got: unknown, want: string): boolean =>
  typeof got === "number" && Math.abs(got - Number(want)) <= 1e-9 + 1e-9 * Math.abs(Number(want));
const METHODS: Record<string, number> = { exact: 0, wilson: 1, bayes: 2 };

type Call = [number, number, number, number, number, number, number, number];

// The eight arguments of a reference row, with the method as a number.
const callOf = (args: string): Call => {
  const f = args.split("|");
  const [a = 0, b = 0, ea = 0, eb = 0, cl = 0] = f.slice(0, 5).map(Number);
  const [name = "", pa = "1", pb = "1"] = f.slice(5);
  return [a, b, ea, eb, cl, METHODS[name] ?? -1, Number(pa), Number(pb)];
};

// Replay one reference row; true when the row has an absent upper limit.
const replay = (line: string): boolean => {
  const [kind = "", args = "", values = ""] = line.split("\t");
  const [wantLow = "", wantHigh = ""] = values.split(" ");
  if (kind === "hardness") {
    const [cells = []] = hardnessRatioInterval(...callOf(args));
    assert.ok(within(cells[0], wantLow) && within(cells[1], wantHigh), line);
    return false;
  }
  const [cells = []] = countRatioInterval(...callOf(args));
  assert.ok(within(cells[0], wantLow), line);
  if (wantHigh !== "none") {
    assert.ok(within(cells[1], wantHigh), line);
    return false;
  }
  // The absent limit is an Excel error value, never a plain number.
  assert.ok(cells[1] instanceof Error && cells[1].message.startsWith("#N/A"), line);
  return true;
};

await test("Given each reference row, when replayed through the Excel functions, then the limits agree", async (): Promise<void> => {
  const wasmPath = process.env.RICEMATH_PHYS_STATS_WASM;
  assert.ok(wasmPath, "RICEMATH_PHYS_STATS_WASM is not set");
  setEngine(await load(await readFile(wasmPath)));
  const text = await readFile(new URL("../../tests/data/count_ratio.tsv", import.meta.url), "utf8");
  const lines = text.split("\n").filter((l) => l.split("\t").length === 3 && !l.startsWith("#"));
  const absent = lines.filter(replay).length;
  assert.equal(lines.length, 42, "the reference rows were read");
  assert.ok(absent >= 1, "a row with an absent limit was replayed");
});

await test("Given an invalid input, when the functions run, then #NUM! names the input", (): void => {
  const named =
    (name: string) =>
    (e: Error): boolean =>
      e.message.startsWith("#NUM!") && e.message.includes(name);
  assert.throws(() => countRatioInterval(5, 2, 0, 1, 0.9, 0, 1, 1), named("exposure_a"));
  assert.throws(() => hardnessRatioInterval(5, 2, 1, 0, 0.9, 1, 1, 1), named("exposure_soft"));
  assert.throws(() => countRatioInterval(5, 2, 1, 1, 0.9, 7, 1, 1), named("method"));
  assert.throws(() => countRatioInterval(5, 2, 1, 1, 1.5, 0, 1, 1), named("cl"));
});
