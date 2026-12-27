import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { test } from "node:test";

const BUILD_TIMEOUT_MS = 120000;
const documentPath = new URL("../../docs/excel.md", import.meta.url);
const examplePath = new URL("../examples/example.ts", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";

function outputBlock(document: string): { text: string; line: number } {
  const start = document.indexOf(marker);
  assert.ok(start >= 0, "example output marker is missing");
  const match = /```text\n([\s\S]*?)```/.exec(document.slice(start));
  assert.ok(match, "example text block is missing");
  const offset = start + match.index + "```text\n".length;
  return { text: match[1] ?? "", line: document.slice(0, offset).split("\n").length };
}

function compareOutput(document: string, actual: string): void {
  const expected = outputBlock(document);
  const lines = expected.text.split("\n");
  const output = actual.split("\n");
  for (let index = 0; index < Math.max(lines.length, output.length); index += 1) {
    assert.equal(
      output[index],
      lines[index],
      `docs/excel.md line ${String(expected.line + index)}`,
    );
  }
}

await test("Given the example, when run, then its output equals the document", (): void => {
  const document = readFileSync(documentPath, "utf8");
  const module = process.env.RICEMATH_PHYS_STATS_WASM;
  assert.ok(module, "RICEMATH_PHYS_STATS_WASM is not set");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", fileURLToPath(examplePath), module],
    { encoding: "utf8", timeout: BUILD_TIMEOUT_MS },
  );
  const reason =
    result.status === null && result.signal
      ? `time limit of ${String(BUILD_TIMEOUT_MS)} ms reached (stopped by ${result.signal})`
      : result.stderr;
  assert.equal(result.status, 0, reason);
  compareOutput(document, result.stdout);
});

await test("Given one changed output line, when compared, then its line is named", (): void => {
  const document = readFileSync(documentPath, "utf8");
  const expected = outputBlock(document);
  const changed = document.replace(
    expected.text,
    `changed\n${expected.text.split("\n").slice(1).join("\n")}`,
  );
  assert.throws(
    (): void => {
      compareOutput(changed, expected.text);
    },
    {
      message: new RegExp(`docs/excel\\.md line ${String(expected.line)}`),
    },
  );
  assert.throws((): void => {
    compareOutput(document, "");
  }, /docs\/excel\.md line/);
});

await test("Given the guide, when checked, then source and all function ids are present", (): void => {
  const document = readFileSync(documentPath, "utf8");
  const blocks = [...document.matchAll(/```ts\n([\s\S]*?)```/g)];
  assert.equal(blocks.length, 1, "one complete example source block");
  assert.equal(blocks[0]?.[1], readFileSync(examplePath, "utf8"));
  const metadata = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  for (const { id } of metadata.functions) {
    assert.ok(document.includes(`\`PHYSSTATS.${id}\``), `missing function ${id}`);
  }
  for (const section of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(document.includes(`## ${section}\n`), `missing section ${section}`);
  }
  assert.match(document, /Do these steps by hand on your computer\./);
  assert.doesNotMatch(document, /TODO/);
});
