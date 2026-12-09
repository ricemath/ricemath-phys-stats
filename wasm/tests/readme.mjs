// Given wasm/js/README.md and the built module, when the first Node example runs, then it prints the
// output of its comments; the sections are in order; every link starts with https://; no line names
// the old repository name.
// Run: node --test wasm/tests/readme.mjs (the gate builds target/wasm/ricemath_phys_stats_wasm.wasm first)
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync } from 'node:fs';
import { mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const js = join(root, 'wasm', 'js');
const readme = await readFile(join(js, 'README.md'), 'utf8');
const lines = readme.split('\n');

const SECTIONS = ['# @ricemath/phys-stats', '## Install', '## Example (Node)', '## Example (browser)',
  '## Functions', '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence'];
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

test('the first Node example runs on the built package and prints the output of its comments', async () => {
  const code = firstBlock('## Example (Node)');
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
});

test('the sections are in the order of the row', () => {
  const found = lines.filter((l) => /^#{1,2} /.test(l) && !l.startsWith('###'));
  assert.deepEqual(found, SECTIONS);
});

test('every link starts with https://', () => {
  const bad = [];
  lines.forEach((line, i) => {
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      if (!m[1].startsWith('https://')) bad.push(`line ${i + 1}: ${m[1]}`);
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
