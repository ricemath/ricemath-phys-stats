// Given tests/data/z_bi_fc_gauss.tsv (read in place) and the built module, when the five on/off and Gaussian
// Feldman-Cousins functions run, then each matches the reference with the tolerance of tests/z_bi_fc_gauss.rs,
// and invalid input throws PhysStatsError without crossing the module boundary.
// Run: node wasm/tests/z_bi_fc_gauss.mjs [path to the wasm module]
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, PhysStatsError } from '../js/phys-stats.js';

const m = await load(await readFile(process.argv[2] ?? 'target/wasm/ricemath_phys_stats_wasm.wasm'));
const text = await readFile(new URL('../../tests/data/z_bi_fc_gauss.tsv', import.meta.url), 'utf8');
const rows = (kind) => text.split('\n').filter((l) => l.startsWith(`${kind}\t`)).map((l) => {
  const [, args, vals] = l.split('\t');
  return { args: args.split('|').map(Number), vals: vals.split(' ').map(Number) };
});
const near = (got, want, tol) => Math.abs(got - want) < tol * Math.max(1, Math.abs(want));

let checked = 0;
for (const type of ['f64']) {
  const s = m[type];
  for (const { args: [on, off, tau], vals: [p, z] } of rows('zbi')) {
    const got = s.onoffPBi(on, off, tau);
    assert.ok(Math.abs(got - p) < 1e-11 * Math.max(Math.abs(p), Number.MIN_VALUE), `p ${on} ${off} ${tau}: ${got} vs ${p}`);
    if (on === 0) {
      assert.throws(() => s.onoffZBi(on, off, tau), PhysStatsError);
    } else {
      assert.ok(near(s.onoffZBi(on, off, tau), z, 1e-11), `z ${on} ${off} ${tau}`);
    }
    checked += 1;
  }
  for (const { args: [mu, cl], vals: [lo, hi] } of rows('fcacc')) {
    const got = s.fcGaussAcceptance(mu, cl);
    assert.ok(near(got.lower, lo, 1e-10) && near(got.upper, hi, 1e-10), `acc ${mu} ${cl}`);
    checked += 1;
  }
  for (const { args: [x, cl], vals: [lo, hi] } of rows('fcint')) {
    const got = s.fcGaussInterval(x, cl);
    assert.ok(near(got.lower, lo, 1e-9) && near(got.upper, hi, 1e-9), `int ${x} ${cl}`);
    checked += 1;
  }
  const scaled = s.fcGaussIntervalSigma(16, 2, 0.9);
  const unit = s.fcGaussInterval(8, 0.9);
  assert.ok(near(scaled.lower, 2 * unit.lower, 1e-12) && near(scaled.upper, 2 * unit.upper, 1e-12));
}
assert.ok(checked > 100, 'the reference rows were read');

// One invalid input for each function: the error names the input.
const named = (name) => (e) => e instanceof PhysStatsError && e.input === name;
assert.throws(() => m.f64.onoffPBi(3, 3, 0), named('tau'));
assert.throws(() => m.f64.onoffZBi(3, 3, Number.NaN), named('tau'));
assert.throws(() => m.f64.fcGaussAcceptance(-1, 0.9), named('m'));
assert.throws(() => m.f64.fcGaussInterval(Number.NaN, 0.9), named('x'));
assert.throws(() => m.f64.fcGaussIntervalSigma(1, 0, 0.9), named('sigma'));
assert.throws(() => m.f64.onoffPBi({ value: 3, stdDev: 0.1 }, 3, 1), (e) => e.code === 'bad_call');
console.log(`wasm z_bi and Feldman-Cousins: ${checked} reference rows`);
