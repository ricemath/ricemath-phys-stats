// A packaged XLL must load without a MinGW runtime installed beside it.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';

const binary = process.argv[2];
assert.ok(binary, 'usage: node check-imports.mjs <xll>');
const result = spawnSync('x86_64-w64-mingw32-objdump', ['-p', binary], {
  encoding: 'utf8',
  timeout: 5000,
  maxBuffer: 256 * 1024 * 1024,
});
assert.ifError(result.error);
assert.equal(result.status, 0, result.stderr);
const imports = [...result.stdout.matchAll(/DLL Name:\s*(\S+)/g)].map((match) => match[1]);
assert.ok(imports.length > 0, 'XLL import table must be readable');
for (const name of imports) {
  assert.doesNotMatch(name, /^lib(?:gcc|stdc\+\+|winpthread).*\.dll$/i,
    `XLL must include compiler support statically: ${name}`);
}
console.log('XLL: no external MinGW runtime DLLs');
