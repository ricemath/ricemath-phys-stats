// Given the wrapper and declarations, their public value and member names agree.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import * as wrapper from '../js/phys-stats.js';

const source = await readFile(new URL('../js/phys-stats.js', import.meta.url), 'utf8');
const types = await readFile(new URL('../js/phys-stats.d.ts', import.meta.url), 'utf8');
const pkg = JSON.parse(await readFile(new URL('../js/package.json', import.meta.url), 'utf8'));
assert.doesNotMatch(source, /export\s*(?:\{|default\b)/);
const names = (text, pattern) => [...text.matchAll(pattern)].map((m) => m[1]).sort();
const values = names(source, /^export\s+(?:async\s+)?(?:const|class|function)\s+(\w+)/gm);
assert.deepEqual(values, Object.keys(wrapper).sort(), 'JavaScript value exports');
assert.deepEqual(names(types, /^export\s+declare\s+(?:const|class|function)\s+(\w+)/gm), values,
  'declaration value exports');
const m = await wrapper.load(await readFile(process.argv[2] ?? 'target/wasm/ricemath_phys_stats_wasm.wasm'));
const members = (name) => {
  const body = types.match(new RegExp(`export interface ${name}[^\\{]*\\{([^}]+)\\}`));
  assert.ok(body, `missing interface ${name}`);
  return [...new Set(names(body[1], /^\s*(\w+)\(/gm))];
};
assert.match(types, /export interface Precision extends Functions\s*\{/);
assert.deepEqual([...members('Functions'), ...members('Precision')].sort(), Object.keys(m.f64).sort(),
  'Functions and Precision members');
assert.deepEqual(Object.keys(m.f32).sort(), Object.keys(m.f64).sort());
assert.equal(pkg.private, undefined, 'the npm package is not private');
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  assert.equal(Object.keys(pkg[key] ?? {}).length, 0, key);
}
console.log(`types check: ${values.length} value exports and ${Object.keys(m.f64).length} precision members`);
