import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/phys-stats.js";
import { setEngine } from "../src/engine.ts";
import {
  fcGaussAcceptance,
  fcGaussInterval,
  fcGaussIntervalSigma,
  onoffPBi,
  onoffZBi,
} from "../src/functions.ts";

interface Row {
  args: number[];
  vals: number[];
}

async function rows(kind: string): Promise<Row[]> {
  const url = new URL("../../tests/data/z_bi_fc_gauss.tsv", import.meta.url);
  const lines = (await readFile(url, "utf8")).split("\n");
  return lines
    .filter((line) => line.startsWith(`${kind}\t`))
    .map((line) => {
      const [, args = "", vals = ""] = line.split("\t");
      return { args: args.split("|").map(Number), vals: vals.split(" ").map(Number) };
    });
}

function near(got: number | undefined, want: number | undefined, tol: number): boolean {
  if (got === undefined || want === undefined) return false;
  return Math.abs(got - want) < tol * Math.max(1, Math.abs(want));
}

async function ready(): Promise<void> { const path = process.env.RICEMATH_PHYS_STATS_WASM; assert.ok(path !== undefined && path !== "", "RICEMATH_PHYS_STATS_WASM is not set"); setEngine(await load(await readFile(path))); }  await test("Given the zbi rows, when the on/off functions run, then they match", async () => { await ready();
  setEngine(await load(await readFile(path)));
  for (const { args, vals } of await rows("zbi")) {
    const [on = 0, off = 0, tau = 0] = args;
    const p = vals[0] ?? Number.NaN;
    assert.ok(Math.abs(onoffPBi(on, off, tau) - p) < 1e-11 * Math.max(Math.abs(p), 1e-300));
    if (on === 0) assert.throws(() => onoffZBi(on, off, tau), /#NUM!/);
    else assert.ok(near(onoffZBi(on, off, tau), vals[1], 1e-11), `z ${args.join(" ")}`);
  }
});

await test("Given the fcacc rows, when the acceptance runs, then it matches", async () => {
  await ready();
  for (const { args, vals } of await rows("fcacc")) {
    const got = fcGaussAcceptance(args[0] ?? 0, args[1] ?? 0)[0];
    assert.ok(near(got?.[0], vals[0], 1e-10) && near(got?.[1], vals[1], 1e-10));
  }
});

await test("Given the fcint rows, when the interval runs, then it matches", async () => {
  await ready();
  for (const { args, vals } of await rows("fcint")) {
    const got = fcGaussInterval(args[0] ?? 0, args[1] ?? 0)[0];
    assert.ok(near(got?.[0], vals[0], 1e-9) && near(got?.[1], vals[1], 1e-9));
  }
  const scaled = fcGaussIntervalSigma(16, 2, 0.9)[0];
  const unit = fcGaussInterval(8, 0.9)[0];
  assert.ok(near(scaled?.[1], 2 * (unit?.[1] ?? Number.NaN), 1e-12));
});

await test("Given invalid input, when a function runs, then #NUM! names the input", () => {
  assert.throws(() => onoffPBi(3, 3, 0), /#NUM!.*\btau\b/);
  assert.throws(() => onoffZBi(3, 3, Number.NaN), /#NUM!.*\btau\b/);
  assert.throws(() => fcGaussAcceptance(-1, 0.9), /#NUM!.*\bm\b/);
  assert.throws(() => fcGaussInterval(Number.NaN, 0.9), /#NUM!.*\bx\b/);
  assert.throws(() => fcGaussIntervalSigma(1, 0, 0.9), /#NUM!.*\bsigma\b/);
});
