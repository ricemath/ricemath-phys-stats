// Given tests/data/fraction_cash.tsv (read in place) and the built module, when cash, cstat, cstat_expected and
// wstat run, then each matches the reference with the tolerance of tests/fraction_cash.rs, and invalid input
// throws PhysStatsError.
// Run: node wasm/tests/fraction_cash.mjs [path to the wasm module]
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, PhysStatsError } from '../js/phys-stats.js';

const m = await load(await readFile(process.argv[2] ?? 'target/wasm/ricemath_phys_stats_wasm.wasm'));
const text = await readFile(new URL('../../tests/data/fraction_cash.tsv', import.meta.url), 'utf8');
const rows = (kind) => text.split('\n').filter((l) => l.startsWith(`${kind}\t`)).map((l) => {
  const [, args, vals] = l.split('\t');
  return { args: args.split('|'), vals: vals.split(' ').map(Number) };
});
const list = (s) => s.split(' ').map(Number);
const near = (got, want) => Math.abs(got - want) <= 1e-9 * Math.max(1, Math.abs(want)) + 1e-14;

let checked = 0;
const s = m.f64;
for (const { args: [c, mo], vals: [v] } of rows('cash')) {
  assert.ok(near(s.cash(list(c), list(mo)), v), `cash ${c}|${mo}`);
  checked += 1;
}
for (const { args: [c, mo], vals: [v] } of rows('cstat')) {
  assert.ok(near(s.cstat(list(c), list(mo)), v), `cstat ${c}|${mo}`);
  checked += 1;
}
for (const { args: [mo], vals: [mean, variance] } of rows('cstat_expected')) {
  const got = s.cstatExpected(list(mo));
  assert.ok(near(got.mean, mean) && near(got.variance, variance), `cstat_expected ${mo}`);
  checked += 1;
}
for (const { args: [on, off, tau, mo], vals: [v] } of rows('wstat')) {
  assert.ok(near(s.wstat(Number(tau), list(on), list(off), list(mo)), v), `wstat ${on}|${off}`);
  checked += 1;
}
assert.ok(checked >= 7, 'the reference rows were read');
assert.equal(typeof m.f32.cash([1], [1]), 'number');

// One invalid input for each function: the error names the input.
const named = (name) => (e) => e instanceof PhysStatsError && e.input === name;
assert.throws(() => s.cash([1_000_001], [1]), named('counts'));
assert.throws(() => s.cash([1], [-1]), named('model'));
assert.throws(() => s.cstat([1], [-1]), named('model'));
assert.throws(() => s.cstatExpected([0]), named('model'));
assert.throws(() => s.wstat(0, [1], [1], [0]), named('tau'));
assert.throws(() => s.cash([1, 2], [1]), (e) => e.code === 'bad_call');
assert.throws(() => s.cash(1, [1]), (e) => e.code === 'bad_call');
console.log(`wasm cash, cstat, cstat_expected, wstat: ${checked} reference rows`);
