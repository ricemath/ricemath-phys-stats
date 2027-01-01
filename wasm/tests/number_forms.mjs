// Given the number-form inventory, every supported form must exist and preserve plain results.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { load } from '../js/phys-stats.js';

const stats = await load(await readFile('target/wasm/ricemath_phys_stats_wasm.wasm'));

test('forms exist', () => {
  assert.equal(typeof stats.f64.normalSfRatio, 'function');
});

test('rounded ratio forms reject integers that lose bits', () => {
  assert.throws(() => stats.f64.normalSfRatio(9007199254740993n));
  assert.throws(() => stats.f64.normalSfRatio({ num: 1n, den: 0n }));
});

const page = await readFile(new URL('../js/README.md', import.meta.url), 'utf8');
const inventory = (await readFile('docs/number-forms.tsv', 'utf8')).trimEnd().split('\n');
const columns = inventory.shift().split('\t');
const rows = inventory.map((line) => Object.fromEntries(line.split('\t').map((v, i) => [columns[i], v])));
const camel = (s) => s.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
const counts = new Set(['k', 'n', 'nOn', 'nOff', 'counts', 'onCounts', 'offCounts']);
const declarations = await readFile(new URL('../js/phys-stats.d.ts', import.meta.url), 'utf8');

// Decimal examples are converted to integer fractions without passing through a binary float.
function fraction(value) {
  const [mantissa, exponent = '0'] = String(value).split('e');
  const digits = (mantissa.split('.')[1] ?? '').length - Number(exponent);
  const num = BigInt(mantissa.replace('.', '')) * 10n ** BigInt(Math.max(0, -digits));
  const den = 10n ** BigInt(Math.max(0, digits));
  return den === 1n ? num : { num, den };
}

function examples(row) {
  const source = row.example.replace(/_f(?:32|64)/g, '').replaceAll('&[', '[')
    .replaceAll('RatioMethod::Exact', "'exact'");
  // The table is repository data containing numeric argument expressions only.
  const args = new Function(`return [${source}];`)();
  if (row.function === 'wstat') return [args[2], args[0], args[1], args[3]];
  return args;
}

function outcome(call) {
  try { return { value: call() }; } catch (error) {
    return { status: error.status, code: error.code, input: error.input };
  }
}

for (const row of rows.filter((r) => r.f64 !== '-')) {
  const member = camel(row.function);
  test(`${row.function}: inventory coverage and example for every form`, () => {
    if (typeof stats.f64[member] !== 'function') {
      assert.equal(row.function, 'onoff_profile_b_batch', 'unexpected missing binding');
      assert.ok(page.includes('`onoff_profile_b_batch`'));
      assert.match(page, /caller-owned output and per-item error buffers/);
      return;
    }
    const match = declarations.match(new RegExp(`^  ${member}\\((.+)\\):`, 'm'));
    const parameters = match[1].split(', ').map((p) => p.split(': ')[0]);
    const args = examples(row);
    for (const precision of [stats.f64, stats.f32]) {
      for (const [column, suffix] of [['f32', 'F32'], ['ratio', 'Ratio'], ['integer', 'I64']]) {
        if (row[column] === '-') {
          assert.equal(precision[member + suffix], undefined);
          continue;
        }
        assert.equal(typeof precision[member + suffix], 'function', member + suffix);
        const keep = new Set(counts);
        if (member === 'countRatioInterval' || member === 'hardnessRatioInterval') {
          for (const name of ['a', 'b', 'hard', 'soft']) keep.add(name);
        }
        const plain = suffix === 'I64' ? args.map((v, i) => keep.has(parameters[i])
          || typeof v === 'string' ? v : Array.isArray(v) ? v.map(Math.round) : Math.round(v)) : args;
        const convert = suffix === 'F32' ? Math.fround : suffix === 'I64' ? BigInt : fraction;
        const converted = plain.map((v, i) => keep.has(parameters[i]) || typeof v === 'string'
          ? v : Array.isArray(v) ? v.map(convert) : convert(v));
        const expected = suffix === 'F32' ? stats.f32 : precision;
        assert.deepEqual(outcome(() => precision[member + suffix](...converted)),
          outcome(() => expected[member](...plain)), member + suffix);
      }
    }
  });
}

test('bigint boundaries, mixed ratios, signs and zero denominators', () => {
  const f = stats.f64;
  for (const invalid of [1n << 63n, -(1n << 63n) - 1n, { num: 1n, den: 1n << 63n },
    { num: 1, den: 2n }, 0.5, null, { num: 1n, den: 0n }]) {
    assert.throws(() => f.normalSfRatio(invalid), { code: 'bad_call' });
  }
  assert.equal(f.normalSfRatio(-(1n << 63n)), f.normalSf(Number(-(1n << 63n))));
  assert.equal(f.normalSfRatio({ num: 0n, den: -2n }), f.normalSf(0));
  assert.equal(f.normalSfRatio({ num: -1n, den: -3n }), f.normalSf(1 / 3));
  assert.equal(f.asimovDiscoveryZRatio(1n, { num: 3n, den: 2n }), f.asimovDiscoveryZ(1, 1.5));
  assert.throws(() => f.normalSfRatio({ num: 18014398509481986n, den: 2n }), { code: 'bad_call' });
  assert.equal(f.normalSfRatio({ num: 18014398509481986n, den: 4n }), f.normalSf(4503599627370496.5));
  assert.throws(() => f.normalSfI64({ num: 1n, den: 2n }), { code: 'bad_call' });
  assert.equal(f.normalSfF32(Number.MAX_VALUE), stats.f32.normalSf(Infinity));
  assert.throws(() => f.asimovDiscoveryZF32(Number.MAX_VALUE, 1));
  assert.throws(() => f.normalSfF32(1n), { code: 'bad_call' });
  assert.throws(() => f.normalSfRatio(), { code: 'bad_call' });
  assert.deepEqual(f.countRatioIntervalRatio(5, 2, 1n, 1n, { num: 9n, den: 10n },
    { kind: 'bayes', priorA: 1n, priorB: { num: 1n, den: 2n } }),
  f.countRatioInterval(5, 2, 1, 1, 0.9, { kind: 'bayes', priorA: 1, priorB: 0.5 }));
});

test('Number types examples print their documented output', () => {
  const section = page.split('## Number types\n')[1].split('\n## ')[0];
  const code = section.match(/```js\n([\s\S]*?)\n```/)[1];
  const expected = [...code.matchAll(/^\/\/ (.*)$/gm)].map((m) => m[1]);
  const output = [];
  new Function('stats', 'console', code)(stats, { log: (value) => output.push(String(value)) });
  assert.deepEqual(output, expected);
});
