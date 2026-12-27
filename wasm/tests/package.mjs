// Given the output of wasm/build-npm.sh, when wasm/js is packed with npm pack and the tarball is
// installed, then load() with no argument and load(bytes) give the recorded fixture results.
// Run: bash wasm/build-npm.sh && node --test wasm/tests/package.mjs
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, before, test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const js = join(root, 'wasm', 'js');
const pkg = JSON.parse(await readFile(join(js, 'package.json'), 'utf8'));
const npm = process.platform === 'win32' ? 'npm.cmd' : 'npm';
const quiet = { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] };

/** Recorded results: the first successful f64 line of the fixture replay stream. */
async function recordedLine() {
  const path = process.env.RICEMATH_PHYS_STATS_RESULTS ?? join(root, 'target', 'wasm', 'fixture_results.tsv');
  const text = existsSync(path)
    ? await readFile(path, 'utf8')
    : execFileSync('cargo', ['run', '--locked', '--quiet', '-p', 'ricemath-phys-stats-wasm', '--example',
      'fixture_results'], { ...quiet, cwd: root, maxBuffer: 1 << 28 });
  for (const line of text.split('\n')) {
    const [tag, type, id, label, args, bits, status] = line.split('\t');
    if (tag === 'R' && type === 'f64' && status === '0' && bits !== '-') return { id: Number(id), label, args, bits };
  }
  throw new Error('no successful f64 line in the recorded results');
}

let work = '';
/** @type {{ files: { path: string }[], filename: string }} */
let packed;

before(async () => {
  work = await mkdtemp(join(tmpdir(), 'phys-stats-npm-'));
  const out = execFileSync(npm, ['pack', '--json', '--pack-destination', work], { ...quiet, cwd: js });
  [packed] = JSON.parse(out);
});

after(async () => {
  if (work) await rm(work, { recursive: true, force: true });
});

test('package.json is publishable and matches the root Cargo.toml version', async () => {
  assert.equal(pkg.private, undefined);
  assert.equal(pkg.name, '@ricemath/phys-stats');
  const cargo = await readFile(join(root, 'Cargo.toml'), 'utf8');
  const version = cargo.match(/^\[package\][^[]*?^version\s*=\s*"([^"]+)"/m);
  assert.ok(version, 'root Cargo.toml version');
  assert.equal(pkg.version, version[1]);
  assert.deepEqual([...pkg.files].sort(), ['LICENSE-APACHE', 'LICENSE-MIT', 'NOTICE', 'README.md',
    'phys-stats.d.ts', 'phys-stats.js', 'phys-stats.wasm']);
  assert.deepEqual(pkg.publishConfig, { access: 'public' });
  assert.equal(pkg.repository.directory, 'wasm/js');
  assert.equal(pkg.engines.node, '>=22');
});

/** Reads the root Cargo.toml `repository` value (the GitHub repository of the crate). */
async function cargoRepository() {
  const cargo = await readFile(join(root, 'Cargo.toml'), 'utf8');
  const repo = cargo.match(/^repository\s*=\s*"([^"]+)"/m);
  assert.ok(repo, 'root Cargo.toml repository');
  return repo[1];
}

test('package.json repository, homepage, bugs, keywords and version name the GitHub repository', async () => {
  const repo = await cargoRepository();
  assert.equal(pkg.repository?.url, `git+${repo}.git`, 'repository.url must be "git+" + Cargo.toml repository + ".git"');
  assert.equal(pkg.repository.directory, 'wasm/js', 'repository.directory must be "wasm/js"');
  assert.ok(typeof pkg.homepage === 'string' && pkg.homepage.startsWith(repo), 'homepage must start with the Cargo.toml repository');
  assert.ok(typeof pkg.bugs?.url === 'string' && pkg.bugs.url.startsWith(repo), 'bugs.url must start with the Cargo.toml repository');
  assert.ok(Array.isArray(pkg.keywords) && pkg.keywords.includes('webassembly') && pkg.keywords.includes('wasm'),
    'keywords must include "webassembly" and "wasm"');
  const cargo = await readFile(join(root, 'Cargo.toml'), 'utf8');
  const version = cargo.match(/^\[package\][^[]*?^version\s*=\s*"([^"]+)"/m);
  assert.equal(pkg.version, version[1], 'version must equal the root Cargo.toml version');
});

test('no file of the packed tarball contains the old name ricemath-phys-stats-rust', async () => {
  const extract = join(work, 'extract');
  await mkdir(extract, { recursive: true });
  execFileSync('tar', ['-xzf', join(work, packed.filename), '-C', extract], quiet);
  const old = 'ricemath-phys-stats-rust';
  for (const file of packed.files) {
    const text = await readFile(join(extract, 'package', file.path), 'utf8');
    assert.ok(!text.includes(old), `tarball file ${file.path} contains "${old}"`);
  }
});

test('build-npm.sh output is present and git-ignored', () => {
  for (const file of ['phys-stats.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(existsSync(join(js, file)), `${file} is missing: run wasm/build-npm.sh`);
    execFileSync('git', ['check-ignore', '-q', join('wasm', 'js', file)], { ...quiet, cwd: root });
  }
});

test('npm tarball carries the root licence texts byte for byte', () => {
  for (const file of ['LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    const rootText = execFileSync('cat', [join(root, file)]);
    const packageText = execFileSync('tar', ['-xOf', join(work, packed.filename), `package/${file}`]);
    assert.deepEqual(packageText, rootText, `${file} in the npm package differs from the repository root`);
  }
});

test('the tarball lists the .wasm file and no file outside the files list', () => {
  const paths = packed.files.map((f) => f.path).sort();
  assert.ok(paths.includes('phys-stats.wasm'), 'tarball must hold phys-stats.wasm');
  const allowed = new Set([...pkg.files, 'package.json']);
  assert.deepEqual(paths.filter((p) => !allowed.has(p)), [], 'files outside the files list');
  assert.deepEqual([...allowed].filter((p) => !paths.includes(p)), [], 'files missing from the tarball');
  console.log(`npm pack file list: ${paths.join(' ')}`);
});

test('installed package: load() with no argument and load(bytes) give the recorded result', async () => {
  const consumer = join(work, 'consumer');
  await mkdir(consumer, { recursive: true });
  await writeFile(join(consumer, 'package.json'), '{"name":"consumer","private":true,"type":"module"}\n');
  execFileSync(npm, ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock',
    join(work, packed.filename)], { ...quiet, cwd: consumer });
  const line = await recordedLine();
  // The script imports the bare package name, so Node resolves it from the installed node_modules.
  await writeFile(join(consumer, 'check.mjs'), `
import { readFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { load } from '@ricemath/phys-stats';
const [id, argsText] = process.argv.slice(2);
const view = new DataView(new ArrayBuffer(8));
const args = argsText === '-' ? [] : argsText.split(',').map((h) => { view.setBigUint64(0, BigInt('0x' + h)); return view.getFloat64(0); });
const bits = (n) => { view.setFloat64(0, n); return view.getBigUint64(0).toString(16).padStart(16, '0'); };
const run = (m) => m.f64.call(m.functionNames[Number(id)], args).map(bits).join(',');
const wasm = createRequire(import.meta.url).resolve('@ricemath/phys-stats').replace(/phys-stats\\.js$/, 'phys-stats.wasm');
console.log(JSON.stringify({ none: run(await load()), bytes: run(await load(await readFile(wasm))) }));
`);
  const out = JSON.parse(execFileSync(process.execPath, ['check.mjs', String(line.id), line.args],
    { ...quiet, cwd: consumer }));
  assert.equal(out.none, line.bits, `load(): ${line.label}`);
  assert.equal(out.bytes, line.bits, `load(bytes): ${line.label}`);
});
