import assert from "node:assert/strict";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";
import * as functions from "../src/functions.ts";
import * as functionsU from "../src/functions_u.ts";
const excel = new URL("../", import.meta.url);
const read = (name: string): string => readFileSync(new URL(name, excel), "utf8");
function sandbox(check: (root: string) => void): void {
  const root = mkdtempSync(join(tmpdir(), "physstats-addin-"));
  try {
    cpSync(excel, join(root, "excel"), { recursive: true });
    check(root);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}
const BUILD_TIMEOUT_MS = 120000;
function run(root: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [join(root, "excel/tools/addin.mjs"), ...args], {
    encoding: "utf8",
    timeout: BUILD_TIMEOUT_MS,
  });
}
function failure(result: ReturnType<typeof spawnSync>): string {
  if (result.status === null && result.signal)
    return `time limit of ${String(BUILD_TIMEOUT_MS)} ms reached (stopped by ${result.signal})`;
  return String(result.stderr);
}
await test("Given generated metadata, when checked, then all 73 functions match", (): void => {
  sandbox((root) => {
    const result = run(root, "functions-json", "--check");
    assert.equal(result.status, 0, failure(result));
    const metadata = JSON.parse(read("generated/functions.json")) as {
      functions: { description: string }[];
    };
    assert.equal(metadata.functions.length, 73);
    for (const fn of metadata.functions) assert.doesNotMatch(fn.description, /[{}*]/);
  });
});
for (const [name, before, after] of [
  ["changed parameter", "Expected signal events", "Changed signal events"],
  ["missing parameter text", "@param s Expected signal events, finite and at least 0.", "@param s"],
  ["missing description", "Median discovery significance of a signal over a known background.", ""],
] as const) {
  await test(`Given ${name}, when metadata checked, then function is named`, (): void => {
    sandbox((root) => {
      const path = "src/functions.ts";
      writeFileSync(join(root, "excel", path), read(path).replace(before, after));
      const result = run(root, "functions-json", "--check");
      assert.equal(result.status, 1);
      assert.match(String(result.stderr), /ASIMOV_DISCOVERY_Z/);
      assert.equal(
        readFileSync(join(root, "excel/generated/functions.json"), "utf8"),
        read("generated/functions.json"),
      );
    });
  });
}
await test("Given manifest, when checked, then version and resources pass", (): void => {
  sandbox((root) => {
    const result = run(root, "check-manifest");
    assert.equal(result.status, 0, failure(result));
  });
});
for (const [name, before, after] of [
  ["namespace", "PHYSSTATS", "OTHER"],
  ["resource", "excel/src/register.js", "excel/src/missing.js"],
  ["URL", "https://localhost:3000", "http://localhost:3000"],
  ["GUID", "d8994089-859c-48d8-ae92-269aec9d564e", "invalid"],
  ["XML", "</Hosts>", "</Wrong>"],
  ["version", "0.1.2.0", "0.2.0.0"],
] as const) {
  await test(`Given wrong ${name}, when manifest checked, then rejected`, (): void => {
    sandbox((root) => {
      const changed = read("manifest.xml").replaceAll(before, after);
      writeFileSync(join(root, "excel/manifest.xml"), changed);
      assert.equal(run(root, "check-manifest").status, 1);
    });
  });
}
await test("Given metadata, when runtime registers, then every id maps to its export", (): void => {
  const metadata = JSON.parse(read("generated/functions.json")) as { functions: { id: string }[] };
  const pairs = [...read("src/register.ts").matchAll(/^  (\w+): (functionsU?)\.(\w+),$/gm)];
  assert.deepEqual(
    pairs.map((pair) => pair[1]).sort(),
    metadata.functions.map((fn) => fn.id).sort(),
  );
  for (const pair of pairs)
    assert.ok((pair[3] ?? "") in (pair[2] === "functionsU" ? functionsU : functions));
});
await test("Given build inputs, when built, then runtime files preserve layout", (): void => {
  sandbox((root) => {
    cpSync(new URL("../../wasm/js", import.meta.url), join(root, "wasm/js"), { recursive: true });
    const out = join(root, "dist");
    const result = run(root, "build", out);
    assert.equal(result.status, 0, failure(result));
    assert.match(String(result.stdout), /SKIPPED: wasm module is not built/);
    for (const path of [
      "src/engine.js",
      "src/functions.js",
      "src/register.js",
      "src/functions.html",
      "generated/functions.json",
      "manifest.xml",
    ]) {
      assert.ok(readFileSync(join(out, "excel", path)).length > 0);
    }
    assert.equal(
      readFileSync(join(out, "wasm/js/phys-stats.js"), "utf8"),
      readFileSync(new URL("../../wasm/js/phys-stats.js", import.meta.url), "utf8"),
    );
    const script = readFileSync(join(out, "excel/src/register.js"), "utf8");
    assert.match(script, /from "\.\.\/\.\.\/wasm\/js\/phys-stats\.js"/);
    mkdirSync(join(root, "target/wasm"), { recursive: true });
    const module = new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0]);
    writeFileSync(join(root, "target/wasm/ricemath_phys_stats_wasm.wasm"), module);
    assert.equal(run(root, "build", out).status, 0);
    assert.deepEqual(
      readFileSync(join(out, "excel/src/ricemath_phys_stats_wasm.wasm")),
      Buffer.from(module),
    );
    rmSync(join(root, "excel/src/functions.html"));
    assert.equal(run(root, "build", out).status, 1);
  });
});
