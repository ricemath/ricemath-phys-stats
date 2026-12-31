import assert from 'node:assert/strict';
import { chmodSync, copyFileSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const tools = ['aarch64-linux-gnu-gcc', 'c++', 'cargo', 'cc', 'clang-tidy', 'cobc',
  'cppcheck', 'dotnet', 'eslint', 'g++', 'gcc', 'gfortran', 'git', 'gnatcheck', 'gnatformat',
  'gnatprove', 'go', 'gofmt', 'gofumpt', 'goimports', 'golangci-lint', 'gprbuild', 'jar',
  'java', 'javac', 'javadoc', 'kotlinc', 'maturin', 'mh_lint', 'mh_metric', 'mh_style',
  'mkoctfile', 'nm', 'node', 'octave', 'perl', 'perlcritic', 'perltidy', 'php', 'podchecker',
  'prettier', 'prove', 'pyright', 'python3', 'qemu-aarch64', 'R', 'Rscript', 'ruff', 'rustup',
  'staticcheck', 'swift', 'swiftc', 'tsc', 'wine', 'x86_64-w64-mingw32-gcc',
  'x86_64-w64-mingw32-objdump'];
const targets = ['aarch64-unknown-linux-gnu', 'thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];

function runGate(options = {}) {
  const root = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
  const bin = join(root, 'bin');
  mkdirSync(bin);
  mkdirSync(join(root, 'tools'));
  for (const file of ['gate.sh', 'gate_tools.sh']) {
    copyFileSync(new URL(`../../tools/${file}`, import.meta.url), join(root, 'tools', file));
  }
  // These stubs stop at the first real check; no build or recursive test runs.
  for (const tool of tools) {
    if (tool === options.missingTool || options.missingTools?.includes(tool)) continue;
    let body = 'exit 0';
    if (tool === 'cargo') body = `
if [[ "$2" == --version ]]; then
  [[ "$1" != '${options.missingComponent ?? ''}' ]]
  exit $?
fi
echo 'unexpected cargo invocation' >&2
exit 73`;
    if (tool === 'rustup') body = options.rustupFails ? 'exit 9'
      : `printf '%s\\n' ${targets.filter(target => target !== options.missingTarget).join(' ')}`;
    if (tool === 'Rscript' && options.missingRPackage) body = 'exit 9';
    if (tool === 'perl') body = `[[ "$1" != '-M${options.missingModule ?? ''}' ]]`;
    if (tool === 'python3') body = options.missingPytest ? 'exit 9'
      : '[[ "$1" == -c ]] && exit 0\nexit 74';
    writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`);
    chmodSync(join(bin, tool), 0o755);
  }
  // The gate uses dirname before checking prerequisites.
  writeFileSync(join(bin, 'dirname'), '#!/bin/bash\nprintf "%s\\n" "${1%/*}"\n');
  chmodSync(join(bin, 'dirname'), 0o755);
  if (options.workflow !== undefined) {
    mkdirSync(join(root, '.github/workflows'), { recursive: true });
    writeFileSync(join(root, '.github/workflows/ci.yml'), options.workflow);
  }
  return spawnSync('/bin/bash', ['tools/gate.sh'], {
    cwd: root, env: { HOME: root, PATH: bin }, encoding: 'utf8', timeout: 3000,
  });
}

function failsBeforeBuild(options, message) {
  const result = runGate(options);
  assert.equal(result.error, undefined);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok((result.stdout + result.stderr).includes(message), result.stdout + result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`missing tool ${tool} fails before cargo`, () => {
    failsBeforeBuild({ missingTool: tool }, `MISSING TOOL: ${tool}`);
  });
}
test('all missing tools are named in one run before cargo', () => {
  const result = runGate({ missingTools: ['cargo', 'node', 'maturin'] });
  assert.equal(result.error, undefined);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  for (const tool of ['cargo', 'node', 'maturin']) {
    assert.ok(result.stdout.includes(`MISSING TOOL: ${tool}`), result.stdout);
  }
  assert.doesNotMatch(result.stdout + result.stderr, /GATE GREEN|unexpected cargo invocation/);
});

for (const [folder, tool] of [['kotlin', 'kotlinc'], ['php', 'php'],
  ['swift', 'swift'], ['vb', 'dotnet']]) {
  test(`${folder} gate fails when ${tool} is missing`, () => {
    const root = mkdtempSync(join(tmpdir(), 'language-missing-tool-'));
    for (const [name, body] of [['dirname', '${1%/*}'], ['readlink', '$2']]) {
      const file = join(root, name);
      writeFileSync(file, `#!/bin/bash\nprintf '%s\\n' "${body}"\n`);
      chmodSync(file, 0o755);
    }
    const script = new URL(`../../${folder}/gate.sh`, import.meta.url).pathname;
    const result = spawnSync('/bin/bash', [script], {
      env: { HOME: root, PATH: root }, encoding: 'utf8', timeout: 3000,
    });
    assert.equal(result.error, undefined);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stdout + result.stderr, new RegExp(`MISSING TOOL: ${tool}`));
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|all checks passed/);
  });
}

for (const target of targets) {
  test(`missing target ${target} fails before cargo`, () => {
    failsBeforeBuild({ missingTarget: target },
      `MISSING TOOL: Rust target ${target} (rustup target add ${target})`);
  });
}
test('rustup failure is explicit', () => {
  failsBeforeBuild({ rustupFails: true }, 'cannot list installed Rust targets');
});
for (const module of ['FFI::Platypus', 'Test2::V0']) {
  test(`missing Perl module ${module} fails`, () => {
    failsBeforeBuild({ missingModule: module }, `MISSING TOOL: Perl module ${module} is missing`);
  });
}
test('missing R package fails', () => {
  failsBeforeBuild({ missingRPackage: true }, 'MISSING TOOL: R package testthat');
});

test('missing pytest fails', () => {
  failsBeforeBuild({ missingPytest: true }, 'MISSING TOOL: Python module pytest is missing');
});
for (const [component, name] of [['fmt', 'rustfmt'], ['clippy', 'clippy']]) {
  test(`missing ${name} fails`, () => {
    failsBeforeBuild({ missingComponent: component }, `MISSING TOOL: Rust component ${name} is missing`);
  });
}
for (const [name, action] of [
  ['tag only', 'actions/checkout@v4'],
  ['short hash', `actions/checkout@${'a'.repeat(39)} # v4`],
  ['long hash', `actions/checkout@${'a'.repeat(41)} # v4`],
  ['nonhex hash', `actions/checkout@${'z'.repeat(40)} # v4`],
  ['missing tag comment', `actions/checkout@${'a'.repeat(40)}`],
]) {
  test(`unpinned workflow action fails: ${name}`, () => {
    failsBeforeBuild({ workflow: `steps:\n  - uses: ${action}` },
      'workflow action must be pinned by full commit hash');
  });
}
for (const [name, workflow] of [
  ['no workflow folder', undefined],
  ['pinned workflow action', `steps:\n  - uses: actions/checkout@${'a'.repeat(40)} # v4\n`],
  ['pinned action subpath', `steps:\n  - uses: owner/repo/path@${'B'.repeat(40)} # v1\n`],
]) {
  test(`${name} reaches the first repository check`, () => {
    const result = runGate({ workflow });
    assert.equal(result.status, 74, result.stdout + result.stderr);
    assert.match(result.stdout, /workflow actions are pinned by full commit hash/);
    assert.match(result.stdout, /release files: CITATION.cff and .zenodo.json/);
    assert.doesNotMatch(result.stdout + result.stderr, /ERROR|SKIPPED|GATE GREEN|unexpected cargo invocation/);
  });
}

test('repository tests are enabled before cargo test and disabled for the unpacked package', () => {
  const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
  const enabled = gate.indexOf('export RICEMATH_REPO_TESTS=1');
  const repositoryTests = gate.indexOf('step "cargo test"');
  assert.ok(enabled >= 0 && enabled < repositoryTests);
  assert.match(gate, /cd "\$\{pkg_dirs\[0\]\}" && unset RICEMATH_REPO_TESTS && PATH=/);
});

const releaseStep = 'step "release files: CITATION.cff and .zenodo.json"';

function checkReleaseFiles(citation, zenodo) {
  const root = mkdtempSync(join(tmpdir(), 'gate-release-files-'));
  writeFileSync(join(root, 'CITATION.cff'), citation);
  writeFileSync(join(root, '.zenodo.json'), zenodo);
  const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
  assert.ok(gate.includes(releaseStep), 'gate must check release metadata');
  const check = gate.split(releaseStep)[1].split('\nstep "')[0];
  return spawnSync('/bin/bash', ['-euc', check], {
    cwd: root, encoding: 'utf8', timeout: 3000,
  });
}

const citation = readFileSync(new URL('../../CITATION.cff', import.meta.url), 'utf8');
function zenodoText() {
  return readFileSync(new URL('../../.zenodo.json', import.meta.url), 'utf8');
}

test('real release files pass the gate step', () => {
  const result = checkReleaseFiles(citation, zenodoText());
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

for (const field of ['doi', 'date-released', 'orcid']) {
  test(`filled citation ${field} fails the gate step`, () => {
    const result = checkReleaseFiles(`${citation}\n${field}: "filled"\n`, zenodoText());
    assert.equal(result.error, undefined);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /CITATION.cff/);
  });
}
for (const field of ['doi', 'publication_date', 'orcid']) {
  test(`filled Zenodo ${field} fails the gate step`, () => {
    const zenodo = JSON.parse(zenodoText());
    if (field === 'orcid') zenodo.creators[0].orcid = 'filled';
    else zenodo[field] = 'filled';
    const result = checkReleaseFiles(citation, JSON.stringify(zenodo));
    assert.equal(result.error, undefined);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /zenodo/);
  });
}

for (const [name, editCitation, editZenodo] of [
  ['mismatched title', text => text, data => { data.title = 'different'; }],
  ['incorrect license', text => text, data => { data.license = 'MIT'; }],
  ['missing DOI', text => text, data => { delete data.doi; }],
  ['second creator ORCID', text => text,
    data => { data.creators.push({ name: 'Rice, Kevin J.', orcid: 'filled' }); }],
  ['nested citation ORCID', text => `${text}\n  - orcid: "filled"\n`, data => {}],
  ['null citation DOI', text => `${text}\ndoi:\n`, data => {}],
  ['incorrect CFF version', text => text.replace('1.2.0', '1.1.0'), data => {}],
]) {
  test(`invalid release metadata fails: ${name}`, () => {
    const zenodo = JSON.parse(zenodoText());
    editZenodo(zenodo);
    const result = checkReleaseFiles(editCitation(citation), JSON.stringify(zenodo));
    assert.equal(result.error, undefined);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /gate: ERROR:/);
  });
}

test('explicit empty citation owner fields pass', () => {
  const result = checkReleaseFiles(
    `${citation}\ndoi: ""\ndate-released: ""\n  orcid: ""\n`, zenodoText());
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test('malformed Zenodo JSON fails', () => {
  const result = checkReleaseFiles(citation, '{');
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /gate: ERROR: release files/);
});

test('CI runs the gate on push and pull request with pinned actions', () => {
  const workflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.match(workflow, /^jobs:\n  gate:\n    runs-on: ubuntu-24.04$/m);
  const uses = workflow.split('\n').filter(line => /\buses:/.test(line));
  assert.equal(uses.length, 1);
  for (const line of uses) assert.match(line, /@[a-f0-9]{40} # v[0-9.]+$/);
  assert.match(workflow, /run: bash \.github\/workflows\/gate-setup\.sh[\s\S]*run: node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]*run: nice -n 10 tools\/gate\.sh/);
});

const gateImage = 'ghcr.io/ricemath/ricemath-gate@sha256:ad930e5e98f76171649eafdd00cad7a1fdb547d96f7a3e5f65a85d20c2404bc9';

test('gate job runs in the shared image by its sha256 digest', () => {
  const workflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  const gate = workflow.split(/^  gate:$/m)[1];
  assert.match(gate, new RegExp(`^    container:\\n      image: ${gateImage.replace(/[.*+?^${}()|[\]\\/]/g, '\\$&')}$`, 'm'));
  assert.doesNotMatch(gate, /ghcr\.io\/ricemath\/ricemath-gate(?!@sha256:[a-f0-9]{64})/);
});

test('gate job checkout has fetch-depth 0', () => {
  const workflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.match(workflow, /uses: actions\/checkout@[a-f0-9]{40} # v[0-9.]+\n        with:\n          fetch-depth: 0\n/);
});

test('gate job adds the workspace to safe.directory', () => {
  const workflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.ok(workflow.includes('run: git config --global --add safe.directory "$GITHUB_WORKSPACE"\n'));
});

test('gate job installs no tool in its steps', () => {
  const workflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.doesNotMatch(workflow, /rustup|setup-node|setup-python|apt-get|npm install|pip install|cargo install/);
});

test('gate-setup.sh installs no tool', () => {
  const setup = readFileSync(new URL('./gate-setup.sh', import.meta.url), 'utf8');
  assert.doesNotMatch(setup, /apt-get|\bapt\b|\bnpm\b|\bpip\b|python3 -m|rustup|cargo install|\bsudo\b|\binstall\b/);
});

test('gate-setup.sh fetches every tracked Cargo.lock', () => {
  const setup = readFileSync(new URL('./gate-setup.sh', import.meta.url), 'utf8');
  assert.ok(setup.includes("for lock in $(git ls-files '*Cargo.lock'); do"));
  assert.ok(setup.includes('cargo fetch --locked --manifest-path "$folder/Cargo.toml"'));
  const run = spawnSync('git', ['ls-files', '*Cargo.lock'], {
    cwd: new URL('../..', import.meta.url), encoding: 'utf8',
  });
  assert.equal(run.status, 0, run.stderr);
  assert.ok(run.stdout.split('\n').includes('python/pyo3/Cargo.lock'));
});

const packageStep = 'step "crates.io package: file list and size"';

function checkPackage(cargoBody) {
  const root = mkdtempSync(join(tmpdir(), 'gate-package-'));
  const bin = join(root, 'bin');
  mkdirSync(bin);
  writeFileSync(join(bin, 'cargo'), `#!/bin/bash\n${cargoBody}\n`);
  chmodSync(join(bin, 'cargo'), 0o755);
  const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
  assert.ok(gate.includes(packageStep), 'gate must check the crates.io package');
  const check = gate.split(packageStep)[1].split('\nstep "')[0];
  return spawnSync('/bin/bash', ['-euc', check], {
    cwd: root, encoding: 'utf8', timeout: 30000,
    env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
  });
}

let repoList;
function packageList() {
  if (repoList === undefined) {
    const run = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
      cwd: new URL('../..', import.meta.url), encoding: 'utf8', timeout: 30000,
    });
    assert.equal(run.status, 0, run.stderr);
    repoList = run.stdout.split('\n').filter(line => line.trim() !== '');
  }
  return repoList;
}
const printList = list => `cat <<'LIST'\n${list.join('\n')}\nLIST`;

test('the package list of this repository passes the gate step', () => {
  const result = checkPackage(printList(packageList()));
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});

test('a path outside the allowed list fails the gate step', () => {
  const result = checkPackage(printList([...packageList(), 'tools/gate.sh']));
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /path not allowed in the package: tools\/gate\.sh/);
});

test('a package without LICENSE-MIT fails the gate step', () => {
  const result = checkPackage(printList(packageList().filter(path => path !== 'LICENSE-MIT')));
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /required file missing from the package: LICENSE-MIT/);
});

test('a failing cargo package fails the gate step', () => {
  const result = checkPackage('echo broken >&2\nexit 1');
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /cargo package --list failed \(exit 1\): broken/);
});

function checkRelease(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.equal((workflow.match(/^on:/gm) ?? []).length, 1);
  assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n/m);
  assert.doesNotMatch(workflow, /pull_request|schedule|branches:/);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.doesNotMatch(workflow, /secrets\./);
  const [, check, publish] = workflow.split(/^  (?:check|publish-crate):$/m);
  assert.ok(check !== undefined && publish !== undefined, 'jobs check and publish-crate');
  assert.match(publish, /^    needs: check$/m);
  assert.match(publish, /^    if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^    environment: crates-io$/m);
  assert.match(publish, /^    permissions:\n      contents: read\n      id-token: write$/m);
  assert.equal((workflow.match(/id-token/g) ?? []).length, 1);
  assert.doesNotMatch(check, /id-token/);
  assert.doesNotMatch(check, /tools\/gate\.sh/);
  for (const job of [check, publish]) assert.match(job, /^    runs-on: ubuntu-24.04$/m);
  const uses = workflow.split('\n').filter(line => /\buses:/.test(line));
  for (const line of uses) assert.match(line, /@[a-f0-9]{40} # \S+$/);
  assert.match(check, /run: cargo package --locked/);
  assert.match(publish, /id: exists[\s\S]*index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}/);
  assert.match(
    publish,
    /- run: cargo publish --locked\n        if: steps\.exists\.outputs\.found == 'false'\n        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n$/,
  );
  assert.equal((publish.match(/CARGO_REGISTRY_TOKEN:/g) ?? []).length, 1);
}

const releaseText = () => readFileSync(new URL('./release.yml', import.meta.url), 'utf8');

test('release workflow publishes from a v tag with trusted publishing and no secret', () => {
  checkRelease(releaseText());
});

test('a release workflow with a stored token at job level fails the check', () => {
  const workflow = releaseText().replace(
    '    environment: crates-io\n',
    '    environment: crates-io\n    env:\n      CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n',
  );
  assert.throws(() => checkRelease(workflow));
});

test('a release workflow with a stored token in a second step fails the check', () => {
  const workflow = releaseText().replace(
    '      - run: cargo publish --locked\n',
    '      - run: echo second\n        env:\n          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n      - run: cargo publish --locked\n',
  );
  assert.throws(() => checkRelease(workflow));
});

test('a release workflow with id-token in the check job fails the check', () => {
  const workflow = releaseText()
    .replace('      id-token: write\n', '')
    .replace('    runs-on: ubuntu-24.04\n    steps:', '    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n    steps:');
  assert.throws(() => checkRelease(workflow));
});

test('a release workflow without the crates-io environment fails the check', () => {
  const workflow = releaseText().replace('    environment: crates-io\n', '');
  assert.throws(() => checkRelease(workflow));
});

test('a release workflow whose check job runs the full gate fails the check', () => {
  const workflow = releaseText().replace(
    '      - run: cargo fetch --locked\n',
    '      - run: nice -n 10 tools/gate.sh\n',
  );
  assert.throws(() => checkRelease(workflow));
});

function releaseCiJobs() {
  const text = readFileSync(new URL('./release-ci.yml', import.meta.url), 'utf8');
  const parts = text.split(/^  (native|musl|emulated):$/m);
  return { native: parts[2], musl: parts[4], emulated: parts[6] };
}

for (const [job, body] of Object.entries(releaseCiJobs())) {
  test(`release-ci.yml: the ${job} job tests the unpacked package`, () => {
    assert.match(body, /cargo package --no-verify --allow-dirty --locked/);
    assert.match(body, /tar -xzf/);
    assert.match(body, /cd [^\n]*\$LIB_CRATE"?-\*/);
  });
}

test('release-ci.yml: the native and the Alpine job check for exactly one .crate file', () => {
  const jobs = releaseCiJobs();
  for (const job of ['native', 'musl', 'emulated']) {
    assert.match(jobs[job], /expected exactly one \.crate file/, job);
  }
});

test('release-ci.yml: the Windows path of the unpacked package goes through cygpath', () => {
  assert.match(releaseCiJobs().native, /RUNNER_OS" = Windows \]; then pkg_dir="\$\(cygpath -u "\$pkg_dir"\)"/);
});
