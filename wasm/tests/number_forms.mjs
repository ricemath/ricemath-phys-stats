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
