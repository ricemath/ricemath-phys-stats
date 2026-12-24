import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/phys-stats.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import * as functionsU from "../src/functions_u.ts";

const path = process.env.RICEMATH_PHYS_STATS_WASM;
assert.ok(path !== undefined && path !== "", "RICEMATH_PHYS_STATS_WASM is not set");
setEngine(await load(await readFile(path)));

const reference = new URL("../../tests/data/uncertain_reference.tsv", import.meta.url);
/** Count inputs of each function in the reference table. */
const counts: Record<string, number> = {
  cls_values: 1,
  cls_upper_limit: 1,
  discovery_p_value: 1,
  lr_discovery_z: 1,
  li_ma_z: 2,
  onoff_profile_b: 2,
  onoff_q: 2,
};
/** Functions whose second field is `count:output` rather than the output alone. */
const withOutput = new Set(["cls_values", "discovery_p_value"]);
const camel = (name: string): string =>
  name.replace(/_([a-z])/g, (_, ch: string) => ch.toUpperCase());
type Fn = (...a: number[]) => (number | string | Error)[][];
const u = functionsU as unknown as Record<string, Fn>;

await test("Given the reference table, when the _U functions run, then value and std_dev agree", async (): Promise<void> => {
  const lines = (await readFile(reference, "utf8")).split("\n");
  let checked = 0;
  for (const line of lines.filter((l) => l !== "" && !l.startsWith("#"))) {
    const f = line.split("\t");
    const name = f[0] ?? "";
    const nc = counts[name] ?? 0;
    const head = (f[1] ?? "").split(":").map(Number);
    const out = withOutput.has(name) ? (head[1] ?? 0) : nc === 0 ? (head[0] ?? 0) : 0;
    const cnt = nc === 0 ? [] : head.slice(0, nc);
    const x = (f[2] ?? "").split(";").map(Number);
    const g = (f[4] ?? "").split(";").map(Number);
    const sds = x.map((v) => 0.05 * Math.abs(v) + 0.01);
    const fn = u[`${camel(name)}U`];
    assert.ok(fn !== undefined, `${name}U is missing`);
    const rows = fn(...cnt, ...x, ...cnt.map(() => 0), ...sds);
    const cells = rows[out] ?? [];
    const value = Number(f[3]);
    const variance = g.reduce((sum, gi, i) => sum + (gi * (sds[i] ?? 0)) ** 2, 0);
    const near = (a: number, b: number): boolean => Math.abs(a - b) <= 1e-9 * Math.abs(b) + 1e-15;
    assert.ok(near(Number(cells[0]), value), `${line}: value ${String(cells[0])}`);
    assert.ok(near(Number(cells[1]), Math.sqrt(variance)), `${line}: std_dev ${String(cells[1])}`);
    checked += 1;
  }
  assert.equal(checked, 86);
});

await test("Given empty std_dev cells, when called, then the value has the plain bits and std_dev is 0", (): void => {
  const plain = functions.asimovDiscoveryZ(5, 10);
  const rows = functionsU.asimovDiscoveryZU(5, 10, undefined as unknown as number, 0);
  assert.deepEqual(rows, [[plain, 0, ""]]);
  const many = functionsU.pValueFromQU(4, 0);
  assert.equal(many.length, 2);
  assert.deepEqual(many[0]?.[0], functions.pValueFromQ(4)[0]?.[0]);
});

await test("Given a bad std_dev, when called, then the error names std_dev", (): void => {
  assert.throws(() => functionsU.asimovDiscoveryZU(5, 10, -1, 0), /std_?dev/i);
  assert.throws(() => functionsU.asimovDiscoveryZU(5, 10, Number.NaN, 0), /std_?dev/i);
});

await test("Given a count with std_dev, when called, then it is refused", (): void => {
  assert.throws(() => functionsU.poissonPmfU(3, 2, 1, 0.1), /#NUM!.*\bn\b.*std_dev/);
  assert.equal(functionsU.poissonPmfU(3, 2, 0, 0.1)[0]?.length, 3);
});
