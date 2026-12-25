// Given the native stream, every fixture call must have equal status, bits and field.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, PhysStatsError } from '../js/phys-stats.js';

const module = await WebAssembly.compile(await readFile(process.argv[2] ?? 'target/wasm/ricemath_phys_stats_wasm.wasm'));
assert.deepEqual(WebAssembly.Module.imports(module), [], 'module must have no imports');
const m = await load(module);
const lines = (await readFile(process.argv[3] ?? 'target/wasm/fixture_results.tsv', 'utf8')).trimEnd().split('\n');
const view = new DataView(new ArrayBuffer(8));
const bits = (n) => {
  view.setFloat64(0, n, false);
  return view.getBigUint64(0, false).toString(16).padStart(16, '0');
};
const numbers = (text) => text === '-' ? [] : text.split(',').map((hex) => {
  assert.match(hex, /^[0-9a-f]{16}$/);
  view.setBigUint64(0, BigInt(`0x${hex}`), false);
  return view.getFloat64(0, false);
});
const seen = { f64: new Set(), f32: new Set() };
let rows = 0;
let differences = 0;
const difference = (message) => {
  differences += 1;
  if (differences <= 20) console.error(message);
};
const end = lines.pop();
assert.match(end ?? '', /^END [0-9]+$/);
for (const line of lines) {
  const fields = line.split('\t');
  assert.equal(fields.length, 8, 'R column count');
  const [tag, type, id, label, argsText, expectedBits, status, field] = fields;
  assert.equal(tag, 'R');
  assert.ok(Object.hasOwn(seen, type), 'precision');
  assert.match(id, /^(?:0|[1-9][0-9]*)$/);
  const fn = m.functionNames[Number(id)];
  assert.ok(fn, `unknown function ${id}`);
  seen[type].add(Number(id));
  const args = numbers(argsText);
  numbers(expectedBits); // Validate the encoding even for a failed call.
  let actualStatus = 0;
  let actualField = '-';
  let actualBits = '-';
  try {
    const result = m[type].call(fn, args);
    actualBits = result.length ? result.map(bits).join(',') : '-';
  } catch (e) {
    if (!(e instanceof PhysStatsError)) throw e;
    actualStatus = e.status;
    actualField = e.input || '-';
  }
  if (String(actualStatus) !== status || actualField !== field || actualBits !== expectedBits) {
    difference(`${type} ${fn} ${label}: expected ${status}/${field}/${expectedBits}; got ${actualStatus}/${actualField}/${actualBits}`);
  }
  rows += 1;
}
if (rows !== Number(end.slice(4))) difference(`END count differs from ${rows}`);
for (const type of Object.keys(seen)) {
  // Functions 30 and up have no row in the common stream. The fraction and Cash C functions have
  // tests/data/fraction_cash.tsv (read by the Rust and C tests); the five z_bi and Gaussian
  // Feldman-Cousins functions are replayed from their own file by wasm/tests/z_bi_fc_gauss.mjs.
  for (let id = 0; id < Math.min(30, m.functionNames.length); id += 1) {
    if (!seen[type].has(id)) difference(`${type}: no fixture line for function ${id}`);
  }
  // Three named members cover scalar, pair and five-field results in both precisions.
  for (const [member, fn, args] of [
    ['asimovDiscoveryZ', 'asimov_discovery_z', [1.1, 2.2]],
    ['pValueFromQ', 'p_value_from_q', [4.1]],
    ['clsExpectedLimits', 'cls_expected_limits', [2.1, 0.9]],
  ]) {
    const named = m[type][member](...args);
    const values = typeof named === 'number' ? [named] : Object.values(named);
    assert.deepEqual(values.map(bits), m[type].call(fn, args).map(bits), `${type}.${member}`);
  }
}
assert.equal(differences, 0, `${differences} replay differences (at most 20 printed)`);
console.log(`wasm replay: ${rows} fixture rows with equal bits`);
