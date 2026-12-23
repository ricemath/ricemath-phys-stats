import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const pom = readFileSync('java/pom.xml', 'utf8');
const cargo = readFileSync('Cargo.toml', 'utf8');
const classes = resolve('target/java/tests');

for (const [name, change] of [
  ['valid POM', text => text],
  ['malformed XML', text => text.slice(0, -20)],
  ['wrong version', text => text.replace(/<version>[^<]+<\/version>/, '<version>0.0.0</version>')],
  ['missing developer', text => text.replace(/<developers>[\s\S]*?<\/developers>/, '')],
  ['missing license URL', text => text.replace('<url>https://opensource.org/license/mit</url>', '')],
  ['missing SCM connection', text => text.replace(/<connection>.*?<\/connection>/, '')],
  ['missing sources', text => text.replace('maven-source-plugin', 'other-plugin')],
]) {
  test(`POM validation: ${name}`, () => {
    const root = mkdtempSync(join(tmpdir(), 'physstats-pom-'));
    mkdirSync(join(root, 'java'));
    writeFileSync(join(root, 'java/pom.xml'), change(pom));
    writeFileSync(join(root, 'Cargo.toml'), cargo);
    const result = spawnSync('java', ['-cp', classes, 'com.ricemath.physstats.PackagingTest'], {
      cwd: root, encoding: 'utf8', timeout: 5000,
    });
    assert.equal(result.error, undefined);
    if (name === 'valid POM') assert.equal(result.status, 0, result.stderr);
    else assert.notEqual(result.status, 0, result.stdout);
  });
}

const selector = resolve('java/ci_jdk.py');
const harness = String.raw`
import hashlib
import io
import json
import os
from pathlib import Path
import runpy
import sys
import tarfile
from unittest.mock import patch
import zipfile

mode, selector, root_text = sys.argv[1:]
root = Path(root_text)
environment = {
    'RUNNER_OS': 'Windows' if mode == 'zip' else 'Linux',
    'RUNNER_ARCH': 'X64', 'RUNNER_TEMP': str(root),
    'GITHUB_ENV': str(root / 'environment'), 'GITHUB_PATH': str(root / 'path'),
}
if mode == 'installed':
    environment['JAVA_HOME_25_X64'] = str(root / 'installed')
archive = io.BytesIO()
if mode == 'zip':
    with zipfile.ZipFile(archive, 'w') as packed:
        packed.writestr('jdk/bin/java.exe', b'test executable')
else:
    with tarfile.open(fileobj=archive, mode='w:gz') as packed:
        entry = tarfile.TarInfo('jdk/bin/java')
        entry.size = len(b'test executable')
        packed.addfile(entry, io.BytesIO(b'test executable'))
content = archive.getvalue()
metadata = json.dumps([{'binary': {'package': {
    'name': 'jdk.zip' if mode == 'zip' else 'jdk.tar.gz',
    'link': 'http://example.invalid/jdk' if mode == 'http' else 'https://example.invalid/jdk',
    'checksum': 'bad' if mode == 'checksum' else hashlib.sha256(content).hexdigest(),
}}}]).encode()
def download(url, **kwargs):
    if mode == 'installed':
        raise AssertionError('Installed JDK must not download')
    return io.BytesIO(metadata if 'api.adoptium.net' in url else content)
with patch.dict(os.environ, environment, clear=True), patch('urllib.request.urlopen', download):
    try:
        runpy.run_path(selector, run_name='__main__')
    except SystemExit as error:
        assert mode in {'checksum', 'http'}, str(error)
        assert not (root / 'environment').exists()
    else:
        assert mode not in {'checksum', 'http'}, 'Rejected input was accepted'
        expected = root / ('installed' if mode == 'installed' else 'physstats-jdk/jdk')
        assert (root / 'environment').read_text() == f'JAVA_HOME={expected}\n'
        assert (root / 'path').read_text() == f'{expected / "bin"}\n'
`;
for (const mode of ['installed', 'tar', 'zip', 'checksum', 'http']) {
  test(`workflow JDK selector: ${mode}`, () => {
    const root = mkdtempSync(join(tmpdir(), 'physstats-jdk-'));
    const result = spawnSync('python3', ['-c', harness, mode, selector, root], {
      encoding: 'utf8', timeout: 5000,
    });
    assert.equal(result.error, undefined);
    assert.equal(result.status, 0, result.stdout + result.stderr);
  });
}
