// Given tests/data/fraction_cash.tsv (read in place), when CASH, CSTAT, CSTAT_EXPECTED and WSTAT
// run over ranges, then each matches the reference at the tolerance of tests/fraction_cash.rs,
// and an invalid input gives #NUM! that names the input.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/phys-stats.js";
import { setEngine } from "../src/engine.ts";
import { cash, cstat, cstatExpected, wstat } from "../src/functions.ts";

const near = (got: number, want: number): boolean =>
  Math.abs(got - want) <= 1e-9 * Math.max(1, Math.abs(want)) + 1e-14;
const numbers = (text: string): number[] => text.split(" ").map(Number);
// A column range, as Excel passes it.
const column = (text: string): number[][] => numbers(text).map((v) => [v]);

const nan = (x: number | undefined): number => x ?? Number.NaN;
const part = (a: string[], i: number): string => a[i] ?? "";

// Check one reference row; false when the row is of another kind.
const checkRow = (line: string): boolean => {
  const [kind, args = "", values = ""] = line.split("\t");
  const a = args.split("|");
  const v = numbers(values);
  if (kind === "cash" || kind === "cstat") {
    const fn = kind === "cash" ? cash : cstat;
    assert.ok(near(fn(column(part(a, 0)), column(part(a, 1))), nan(v[0])), line);
  } else if (kind === "cstat_expected") {
    const [[mean, variance] = []] = cstatExpected(column(part(a, 0)));
    assert.ok(near(nan(mean), nan(v[0])), line);
    assert.ok(near(nan(variance), nan(v[1])), line);
  } else if (kind === "wstat") {
    const got = wstat(Number(a[2]), column(part(a, 0)), column(part(a, 1)), column(part(a, 3)));
    assert.ok(near(got, nan(v[0])), line);
  } else {
    return false;
  }
  return true;
};

await test("cash, cstat, cstat_expected and wstat match the reference data", async (): Promise<void> => {
  const path = process.env.RICEMATH_PHYS_STATS_WASM;
  assert.ok(path !== undefined && path !== "", "RICEMATH_PHYS_STATS_WASM is not set");
  setEngine(await load(await readFile(path)));
  const text = await readFile(
    new URL("../../tests/data/fraction_cash.tsv", import.meta.url),
    "utf8",
  );
  let checked = 0;
  for (const line of text.split("\n")) {
    if (checkRow(line)) {
      checked += 1;
    }
  }
  assert.ok(checked >= 7, "the reference rows were read");
});

await test("an invalid input gives #NUM! that names the input", (): void => {
  assert.throws(() => cash([[1_000_001]], [[1]]), /#NUM!.*counts/);
  assert.throws(() => cstat([[1]], [[-1]]), /#NUM!.*model/);
  assert.throws(() => cstatExpected([[0]]), /#NUM!.*model/);
  assert.throws(() => wstat(0, [[1]], [[1]], [[0]]), /#NUM!.*tau/);
  assert.throws(() => cash([[1], [2]], [[1]]), /#VALUE!/);
});
