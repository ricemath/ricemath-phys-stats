import { readFile } from 'node:fs/promises';
import { load, PhysStatsError } from './phys-stats.js';

const m = await load(await readFile(process.argv[2]));
console.log(`normalSf(3) = ${m.f64.normalSf(3)}`);
console.log(`asimovDiscoveryZ(10, 100) = ${m.f64.asimovDiscoveryZ(10, 100)}`);
console.log(`poissonPmf(10, 3.2) = ${m.f64.poissonPmf(10, 3.2)}`);
console.log(`discoveryPValue(10, 3.2) = ${JSON.stringify(m.f64.discoveryPValue(10, 3.2))}`);
console.log(`sidakPGlobal f32(0.01, 5) = ${m.f32.sidakPGlobal(0.01, 5)}`);
try {
  m.f64.asimovDiscoveryZ(10, 0);
  throw new Error('Expected zero background to fail');
} catch (error) {
  if (!(error instanceof PhysStatsError)) throw error;
  console.log(`error: status=${error.status} code=${error.code} input=${error.input} reason=${error.reason}`);
}
