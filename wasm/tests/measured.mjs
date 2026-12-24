// Given the WebAssembly wrapper, when functions run with measured inputs, then results follow the
// reference table and the plain calls stay as they were.
// Usage: node --test wasm/tests/measured.mjs [path of the .wasm file]
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import test from 'node:test';
import { load, PhysStatsError } from '../js/phys-stats.js';

const wasm = process.argv.find((a) => a.endsWith('.wasm')) ?? 'target/wasm/ricemath_phys_stats_wasm.wasm';
const m = await load(await readFile(wasm));
const tsv = await readFile(new URL('../../tests/data/uncertain_reference.tsv', import.meta.url), 'utf8');

// C name -> [member, number of counts, output names or null]
const kinds = {
  p_value_from_q: ['pValueFromQ', 0, ['p', 'z']],
  p_value_q_tilde: ['pValueQTilde', 0, ['p', 'z']],
  cls_values: ['clsValues', 1, ['cls_sb', 'cls_b', 'cls']],
  discovery_p_value: ['discoveryPValue', 1, ['p', 'z']],
};
const counts = { li_ma_z: 2, onoff_profile_b: 2, onoff_q: 2, cls_upper_limit: 1, lr_discovery_z: 1 };
const camel = (s) => s.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
const rows = tsv.split('\n').filter((l) => l && !l.startsWith('#')).map((l) => l.split('\t'));

function arguments_(name, row) {
  const [member, nc, outs] = kinds[name] ?? [camel(name), counts[name] ?? 0, null];
  const head = row[1].split(':').map(Number);
  const reals = row[2].split(';').map(Number);
  return { member, outs, out: outs ? head[nc] : 0, args: [...head.slice(0, nc), ...reals], nc };
}

const close = (a, b, what) => assert.ok(Math.abs(a - b) <= 1e-9 * Math.abs(b) + 1e-15, `${what}: ${a} against ${b}`);

test('Plain calls keep their result bits and shape', () => {
  const plain = m.f64.poissonPmf(3, 2.3);
  assert.equal(typeof plain, 'number');
  assert.equal(Object.is(plain, m.f64.call('poisson_pmf', [3, 2.3])[0]), true);
  assert.deepEqual(Object.keys(m.f64.pValueFromQ(4.1)), ['p', 'z']);
});

test('Reference agreement: exact inputs, mixed records and the variance', () => {
  for (const row of rows) {
    const { member, outs, out, args, nc } = arguments_(row[0], row);
    const plain = m.f64[member](...args);
    const mixed = args.map((v, i) => (i >= nc && (i - nc) % 2 === 0 ? { value: v, stdDev: 0 } : v));
    const r = m.f64[member](...mixed);
    const o = outs ? r[outs[out]] : r;
    const p = outs ? plain[outs[out]] : plain;
    assert.equal(Object.is(o.value, p), true, `${row[0]} nominal bits`);
    assert.equal(o.stdDev, 0, `${row[0]} exact`);
    close(o.value, Number(row[3]), `${row[0]} value`);
    const want = row[4].split(';').map(Number);
    assert.equal(o.gradient.length, want.length);
    want.forEach((g, i) => close(o.gradient[i], g, `${row[0]} gradient ${i}`));
    // A deviation on the first real input adds g * s.
    const v = args.map((a, i) => (i === nc ? { value: a, stdDev: 1e-3 } : a));
    const w = m.f64[member](...v);
    const q = outs ? w[outs[out]] : w;
    if (q !== null) assert.ok(Math.abs(q.stdDev - Math.abs(q.gradient[0]) * 1e-3) <= 1e-9 * q.stdDev + 1e-15 || q.warnings.length > 0);
  }
});

test('Invalid inputs name the reason', () => {
  class Uncertain {}
  assert.throws(() => m.f64.normalSf(new Uncertain()), (e) => e instanceof PhysStatsError && /correlation/.test(e.reason));
  for (const bad of [-1, Infinity, NaN]) {
    assert.throws(() => m.f64.poissonPmf(3, { value: 2.3, stdDev: bad }),
      (e) => e.code === 'bad_std_dev' && e.input === 'mu' && /stdDev/.test(e.reason));
  }
  assert.throws(() => m.f64.poissonPmf(3, { value: NaN, stdDev: 0.1 }), (e) => e.code === 'invalid_input');
  assert.throws(() => m.f64.poissonPmf({ value: 3, stdDev: 0 }, 2.3), (e) => e.code === 'bad_call');
  assert.throws(() => m.f64.discoveryCount({ value: 2, stdDev: 0.1 }, 1.3), (e) => e.code === 'bad_call');
  assert.throws(() => m.f64.fcAcceptance({ value: 2, stdDev: 0.1 }, 1, 0.9), (e) => e.code === 'bad_call');
});

test('Input limits warn in the result and on the console', () => {
  const seen = [];
  const original = console.warn;
  console.warn = (...a) => seen.push(a.join(' '));
  try {
    const r = m.f64.poissonPmf(3, { value: 0.5, stdDev: 1 });
    assert.ok(r.warnings.includes('near_limit: mu'));
    assert.ok(seen.some((s) => s.includes('near_limit: mu')));
    assert.ok(Number.isFinite(r.value) && Number.isFinite(r.stdDev));
  } finally {
    console.warn = original;
  }
});

test('Results of f32 follow the same shape', () => {
  const r = m.f32.normalSf({ value: 1, stdDev: 0.1 });
  assert.equal(r.gradient.length, 1);
  assert.ok(r.stdDev > 0);
  assert.deepEqual(r.unavailable, {});
});

test('Documentation: plain introduction, then a paired uncertainty section', async () => {
  const readme = await readFile(new URL('../js/README.md', import.meta.url), 'utf8');
  const at = readme.indexOf('## Inputs with an uncertainty');
  assert.ok(at > 0);
  assert.doesNotMatch(readme.slice(0, readme.indexOf("## Functions")), /uncertain|stdDev|measured/i);
  const section = readme.slice(at, readme.indexOf('## Accuracy'));
  assert.match(section, /Plain calls do not change/);
  assert.match(section, /independent/);
  assert.match(section, /gradient/);
  assert.match(section, /m\.f64\.asimovDiscoveryZ\(10, 3\)/);
});
