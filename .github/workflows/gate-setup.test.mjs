import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

// The tools come from the shared gate image, so gate-setup.sh only fetches crates.
// Tool installation cases were removed; gate-prerequisites.mjs proves that gate-setup.sh installs no tool.
const setup = readFileSync(new URL('./gate-setup.sh', import.meta.url), 'utf8');

test('the setup fetches every Cargo.lock of the repository', () => {
  const run = spawnSync('git', ['ls-files', '*Cargo.lock'], {
    cwd: new URL('../..', import.meta.url), encoding: 'utf8',
  });
  assert.equal(run.status, 0, run.stderr);
  const locks = run.stdout.split('\n').filter(line => line !== '');
  assert.ok(locks.includes('python/pyo3/Cargo.lock'));
  // One loop covers every tracked lock: it runs cargo fetch --locked for each Cargo.lock folder.
  assert.ok(setup.includes("for lock in $(git ls-files '*Cargo.lock'); do"), 'no loop over Cargo.lock files');
  assert.match(setup, /folder=\$\(dirname "\$lock"\)\n\s+cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"/);
  assert.equal(locks.length, 2);
  assert.doesNotMatch(setup, /apt-get|rustup|npm install|pip install|cargo install/);
});
