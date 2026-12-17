import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const setup = readFileSync(new URL('./gate-setup.sh', import.meta.url), 'utf8');
const gateText = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');

// Each tool, module or target of the gate, and the setup text that provides it.
const provided = {
  'clang-tidy': 'clang-tidy',
  cppcheck: 'cppcheck',
  perlcritic: 'libperl-critic-perl',
  perltidy: 'perltidy',
  prove: 'libtest2-suite-perl',
  ruff: 'ruff==',
  tsc: 'typescript@',
  nm: 'binutils',
  'c++': 'build-essential',
  'g++': 'build-essential',
  gcc: 'build-essential',
  cc: 'build-essential',
  'FFI::Platypus': 'libffi-platypus-perl',
  'Test2::V0': 'libtest2-suite-perl',
  pytest: 'pytest==',
  'aarch64-linux-gnu-gcc': 'gcc-aarch64-linux-gnu',
  'qemu-aarch64': 'qemu-user',
  'aarch64-unknown-linux-gnu': 'aarch64-unknown-linux-gnu',
  'thumbv7em-none-eabihf': 'thumbv7em-none-eabihf',
  'wasm32-unknown-unknown': 'wasm32-unknown-unknown',
};
// These come with the runner image or the workflow steps.
const imageTools = ['cargo', 'node', 'perl', 'python3', 'rustup'];

function check(text, name) {
  assert.ok(text.includes(provided[name]), `gate-setup.sh does not install ${name}`);
}

for (const name of Object.keys(provided)) {
  test(`setup installs ${name}`, () => check(setup, name));
  test(`setup without ${name} fails and names it`, () => {
    const without = setup.split(provided[name]).join('');
    assert.throws(() => check(without, name), error => error.message.includes(name));
  });
}

test('every tool of the gate list is installed or part of the runner image', () => {
  const list = gateText.match(/^for tool in (.+); do$/m)[1].split(' ');
  for (const tool of list) {
    assert.ok(imageTools.includes(tool) || tool in provided, `gate tool ${tool} has no setup entry`);
  }
});

test('the setup fetches every Cargo.lock of the repository', () => {
  const run = spawnSync('git', ['ls-files', '*Cargo.lock'], {
    cwd: new URL('../..', import.meta.url), encoding: 'utf8',
  });
  assert.equal(run.status, 0, run.stderr);
  const locks = run.stdout.split('\n').filter(line => line !== '');
  assert.ok(locks.includes('python/pyo3/Cargo.lock'));
  for (const lock of locks) {
    const dir = lock.slice(0, -'Cargo.lock'.length);
    const wanted = dir === '' ? /cargo fetch --locked$/m
      : new RegExp(`cargo fetch --locked --manifest-path ${dir}Cargo\\.toml$`, 'm');
    assert.match(setup, wanted, `no cargo fetch for ${lock}`);
  }
});
