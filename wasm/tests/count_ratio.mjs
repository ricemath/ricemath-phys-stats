// Given each row of tests/data/count_ratio.tsv (read in place) and the built module, when countRatioInterval and
// hardnessRatioInterval run, then the limits agree with the reference within 1e-9 (absolute plus relative), a limit
// that does not exist is null (not a number), and invalid input throws PhysStatsError.
// Run: node wasm/tests/count_ratio.mjs [path to the wasm module]
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, PhysStatsError } from '../js/phys-stats.js';

const m = await load(await readFile(process.argv[2] ?? 'target/wasm/ricemath_phys_stats_wasm.wasm'));
const text = await readFile(new URL('../../tests/data/count_ratio.tsv', import.meta.url), 'utf8');
const within = (got, want) => Math.abs(got - want) <= 1e-9 + 1e-9 * Math.abs(want);
const methodOf = (f) => (f[5] === 'bayes' ? { kind: 'bayes', priorA: Number(f[6]), priorB: Number(f[7]) } : f[5]);

let rows = 0;
let absent = 0;
for (const line of text.split('\n')) {
  const cols = line.split('\t');
  if (cols.length !== 3 || line.startsWith('#')) continue;
  const f = cols[1].split('|');
  const [a, b, ea, eb, cl] = f.slice(0, 5).map(Number);
  const [wantLo, wantHi] = cols[2].split(' ');
  rows += 1;
  if (cols[0] === 'ratio') {
    const r = m.f64.countRatioInterval(a, b, ea, eb, cl, methodOf(f));
    assert.ok(within(r.low, Number(wantLo)), `low of ${line}`);
    if (wantHi === 'none') {
      assert.equal(r.high, null, `absent high of ${line}`);
      assert.notEqual(typeof r.high, 'number');
      absent += 1;
    } else {
      assert.ok(within(r.high, Number(wantHi)), `high of ${line}`);
    }
  } else {
    const r = m.f64.hardnessRatioInterval(a, b, ea, eb, cl, methodOf(f));
    assert.ok(within(r.low, Number(wantLo)) && within(r.high, Number(wantHi)), `hardness of ${line}`);
  }
}
assert.equal(rows, 42, 'the reference rows were read');
assert.ok(absent >= 1, 'a row with an absent limit was replayed');
assert.equal(typeof m.f32.countRatioInterval(5, 2, 1, 1, 0.9, 'exact').low, 'number');

// Invalid input names the input; a bad method or argument count is a bad call.
const named = (name) => (e) => e instanceof PhysStatsError && e.input === name;
assert.throws(() => m.f64.countRatioInterval(5, 2, 0, 1, 0.9, 'exact'), named('exposure_a'));
assert.throws(() => m.f64.countRatioInterval(0, 0, 1, 1, 0.9, 'exact'), (e) => e instanceof PhysStatsError);
assert.throws(() => m.f64.hardnessRatioInterval(5, 2, 1, 0, 0.9, 'exact'), named('exposure_soft'));
assert.throws(() => m.f64.countRatioInterval(5, 2, 1, 1, 1.5, 'exact'), named('cl'));
assert.throws(() => m.f64.countRatioInterval(5, 2, 1, 1, 0.9, 'other'), (e) => e.code === 'bad_call');
assert.throws(() => m.f64.hardnessRatioInterval(5, 2, 1, 1, 0.9), (e) => e.code === 'bad_call');
console.log(`wasm count ratio and hardness ratio: ${rows} reference rows, ${absent} with an absent limit`);
