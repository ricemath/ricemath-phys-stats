// Given wasm/js/README.md and the built module, when the Node examples and the example of each function run,
// then each prints the output that the page shows; the sections are in order; every link starts with https://; no line names
// the old repository name.
// Run: node --test wasm/tests/readme.mjs (the gate builds target/wasm/ricemath_phys_stats_wasm.wasm first)
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync } from 'node:fs';
import { mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { format } from 'node:util';
import { fileURLToPath, pathToFileURL } from 'node:url';

const AsyncFunction = (async () => {}).constructor;
const root = fileURLToPath(new URL('../../', import.meta.url));
const js = join(root, 'wasm', 'js');
const readme = await readFile(join(js, 'README.md'), 'utf8');
const lines = readme.split('\n');

const SECTIONS = ['# @ricemath/phys-stats, for JavaScript and TypeScript', '## Install', '## Quick start',
  '## Functions', '## Errors', '## Number types', '## Inputs with an uncertainty', '## Accuracy', '## Release notes', '## Help', '## Technical notes'];
const OLD_NAME = 'ricemath-phys-stats-rust';

/** The first code block after the heading, outside other fences: its language and text. */
function firstBlock(heading) {
  const start = lines.indexOf(heading);
  assert.ok(start >= 0, `missing heading ${heading}`);
  const open = lines.findIndex((l, i) => i > start && l.startsWith('```'));
  const close = lines.findIndex((l, i) => i > open && l === '```');
  assert.ok(open > start && close > open, `no code block after ${heading}`);
  return lines.slice(open + 1, close).join('\n');
}

/** Pairs the printed values with the `// ` comment lines that follow each console.log call. */
function expectedOutput(code) {
  const out = [];
  const src = code.split('\n');
  for (let i = 0; i < src.length; i += 1) {
    const call = src[i].match(/^\s*(?:if \(.*\) )?console\.log\(/);
    if (!call) continue;
    const next = src[i + 1] ?? '';
    const comment = next.match(/^\s*\/\/ (.*)$/);
    assert.ok(comment, `line ${i + 1} of the example has console.log and no expected output comment`);
    out.push(comment[1]);
  }
  return out;
}

function wasmPath() {
  const candidates = [process.env.RICEMATH_PHYS_STATS_WASM,
    join(root, 'target', 'wasm', 'ricemath_phys_stats_wasm.wasm'), join(js, 'phys-stats.wasm')];
  const found = candidates.find((p) => p && existsSync(p));
  assert.ok(found, 'built module not found: build target/wasm/ricemath_phys_stats_wasm.wasm first');
  return found;
}

/** Runs one Node example of the Quick start in the package layout and compares it with its comments. */
async function runQuickStart(heading) {
  const code = firstBlock(heading);
  assert.ok(code.includes("from '@ricemath/phys-stats'"), 'the example imports the package name');
  assert.ok(code.includes('await load()'), 'the example calls load() with no argument');
  const dir = await mkdtemp(join(tmpdir(), 'phys-stats-readme-'));
  try {
    // The package layout: phys-stats.js and phys-stats.wasm side by side.
    copyFileSync(join(js, 'phys-stats.js'), join(dir, 'phys-stats.js'));
    copyFileSync(wasmPath(), join(dir, 'phys-stats.wasm'));
    await writeFile(join(dir, 'example.mjs'), code.replace("from '@ricemath/phys-stats'", "from './phys-stats.js'"));
    const stdout = execFileSync(process.execPath, [join(dir, 'example.mjs')], { encoding: 'utf8', cwd: dir });
    assert.deepEqual(stdout.trimEnd().split('\n'), expectedOutput(code));
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
}

test('the Node example that gets a result prints the output of its comments', async () => {
  await runQuickStart('### Node: get a result');
});

test('the Node example that shows an error prints the output of its comments', async () => {
  await runQuickStart('### Node: show an error');
});

test('the example of each function runs on the built module and prints the output that the page shows', async () => {
  const sectionAt = lines.indexOf('## Functions');
  const end = lines.indexOf('## Errors');
  const blocks = [];
  let name = null;
  for (let i = sectionAt; i < end; i += 1) {
    const head = lines[i].match(/^### `(\w+)`$/);
    if (head) name = head[1];
    if (name && lines[i] === '  ```js') {
      const closeJs = lines.findIndex((l, k) => k > i && l === '  ```');
      assert.equal(lines[closeJs + 2], '  ```text', `${name}: the output block must follow the example`);
      const closeText = lines.findIndex((l, k) => k > closeJs + 2 && l === '  ```');
      const strip = (a, b) => lines.slice(a, b).map((l) => l.slice(2)).join('\n');
      blocks.push({ name, code: strip(i + 1, closeJs), want: strip(closeJs + 3, closeText) });
      name = null;
    }
  }
  assert.equal(blocks.length, 45, 'one example for each of the 45 functions');
  const module = await import(pathToFileURL(join(js, 'phys-stats.js')));
  const stats = await module.load(await readFile(wasmPath()));
  let printed = [];
  const fake = { log: (...a) => printed.push(format(...a)) };
  for (const { name: fn, code, want } of blocks) {
    printed = [];
    await new AsyncFunction('stats', 'console', code)(stats, fake);
    assert.equal(printed.join('\n'), want, `${fn}: the output differs from the page`);
  }
});

test('the sections are in the order of the row', () => {
  const found = lines.filter((l) => /^#{1,2} /.test(l) && !l.startsWith('###'));
  assert.deepEqual(found, SECTIONS);
});

test('every link starts with https:// or # (a link inside the page)', () => {
  const bad = [];
  lines.forEach((line, i) => {
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      if (!m[1].startsWith('https://') && !m[1].startsWith('#')) bad.push(`line ${i + 1}: ${m[1]}`);
    }
    for (const m of line.matchAll(/\b(?:http|ftp|file):\/\/\S+/g)) {
      if (!m[0].startsWith('https://')) bad.push(`line ${i + 1}: ${m[0]}`);
    }
  });
  assert.deepEqual(bad, [], 'links that do not start with https://');
});

test('no line names ricemath-phys-stats-rust', () => {
  const bad = lines.map((l, i) => (l.includes(OLD_NAME) ? i + 1 : 0)).filter(Boolean);
  assert.deepEqual(bad, [], `wasm/js/README.md names ${OLD_NAME} on line(s) ${bad.join(', ')}`);
});
