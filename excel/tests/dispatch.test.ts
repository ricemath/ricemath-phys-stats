import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { load } from '../../wasm/js/phys-stats.js';
import { engine, setEngine } from '../src/engine.ts';
import {
  asimovDiscoveryZ,
  asimovDiscoveryZUnc,
  asimovExclusionZ,
  normalSf,
} from '../src/functions.ts';

function bits(x: number): bigint {
  return new DataView(new Float64Array([x]).buffer).getBigUint64(0);
}

await test('engine() before setEngine throws', (): void => {
  assert.throws(() => engine(), /setEngine/);
});

await test('functions equal the wrapper bit for bit', async (): Promise<void> => {
  const path = process.env.RICEMATH_PHYS_STATS_WASM;
  assert.ok(path !== undefined && path !== '', 'RICEMATH_PHYS_STATS_WASM is not set');
  const wasm = await load(await readFile(path));
  setEngine(wasm);
  const f = wasm.f64;
  assert.equal(bits(asimovDiscoveryZ(5, 10)), bits(f.asimovDiscoveryZ(5, 10)));
  assert.equal(bits(asimovDiscoveryZUnc(5, 10, 1)), bits(f.asimovDiscoveryZUnc(5, 10, 1)));
  assert.equal(bits(asimovExclusionZ(5, 10)), bits(f.asimovExclusionZ(5, 10)));
  assert.equal(bits(normalSf(1.5)), bits(f.normalSf(1.5)));
});

await test('invalid input throws #NUM! naming the input', (): void => {
  assert.throws(() => asimovDiscoveryZ(1, 0), /#NUM!.*\bb\b/);
  assert.throws(() => normalSf(Number.NaN), /#NUM!.*\bz\b/);
});
