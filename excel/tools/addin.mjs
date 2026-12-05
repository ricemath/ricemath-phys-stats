import {
  readFileSync,
  readdirSync,
  mkdirSync,
  writeFileSync,
  copyFileSync,
  existsSync,
} from "node:fs";
import { resolve, dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const read = (path) => readFileSync(join(root, path), "utf8");
const require = (ok, message) => {
  if (!ok) throw new Error(message);
};
const assets = ["excel/src/functions.html", "excel/generated/functions.json", "excel/manifest.xml"];
const scripts = ["excel/src/engine.js", "excel/src/functions.js", "excel/src/register.js"];

function metadata() {
  const functions = [];
  for (const file of readdirSync(join(root, "excel/src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = read(`excel/src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export const (\w+)\s*=\s*\(([^)]*)\):\s*(number(?:\[\])*)\s*=>/g,
    )) {
      const lines = match[1].split("\n").map((line) => line.replace(/^\s*\* ?/, "").trim());
      const tag = lines.find((line) => line.startsWith("@customfunction"));
      if (!tag) continue;
      const id = tag.slice(15).trim();
      const fail = (ok, text) => require(ok, `${id || match[2]}: ${text}`);
      fail(/^[A-Z][A-Z0-9_]*$/.test(id), "invalid id");
      const description = lines
        .slice(
          0,
          lines.findIndex((line) => line.startsWith("@")),
        )
        .join(" ")
        .trim();
      fail(description, "missing description");
      const params = lines.filter((line) => line.startsWith("@param"));
      const parameters = match[3]
        .split(",")
        .filter((part) => part.trim())
        .map((part, index) => {
          const [, name, type] = /^\s*(\w+):\s*(number(?:\[\])*)\s*$/.exec(part) ?? [];
          const [, documented, text] = /^@param (\w+)\s+(.+)$/.exec(params[index] ?? "") ?? [];
          fail(name && documented === name && text, `missing @param text for ${name ?? part}`);
          return {
            name,
            description: text,
            type: "number",
            dimensionality: type.endsWith("[][]") ? "matrix" : "scalar",
          };
        });
      fail(parameters.length === params.length, "parameter count differs");
      fail(!functions.some((fn) => fn.id === id), "duplicate id");
      functions.push({
        id,
        name: id,
        description,
        parameters,
        result: { type: "number", dimensionality: match[4].endsWith("[][]") ? "matrix" : "scalar" },
      });
    }
    require((source.match(/@customfunction\b/g) ?? []).length ===
      functions.filter((fn) => source.includes(`@customfunction ${fn.id}\n`))
        .length, `${file}: unsupported customfunction declaration`);
  }
  return functions;
}
function functionsJson(check) {
  const functions = metadata();
  const text = JSON.stringify({ functions }, null, 2) + "\n";
  const path = "excel/generated/functions.json";
  if (check) {
    const actual = existsSync(join(root, path)) ? read(path).split("\n") : [];
    const expected = text.split("\n");
    const line = expected.findIndex((value, index) => value !== actual[index]);
    if (line >= 0 || actual.length !== expected.length) {
      const n = line < 0 ? expected.length : line;
      const id =
        expected
          .slice(0, n + 1)
          .join("\n")
          .match(/"id": "([^"\n]+)"/g)
          ?.at(-1) ?? "metadata";
      throw new Error(`${path}:${n + 1}: first differing line (${id})`);
    }
  } else {
    mkdirSync(join(root, "excel/generated"), { recursive: true });
    writeFileSync(join(root, path), text);
  }
}
// Parse the manifest's XML subset without dependencies, DTDs, or external entities.
function xml(text) {
  const stack = [],
    elements = [];
  let roots = 0;
  const tokens = text.match(/<!--[\s\S]*?-->|<\?xml [^?]*\?>|<[^>]*>|[^<]+/g) ?? [];
  require(tokens.join("") === text, "malformed XML");
  for (const token of tokens) {
    if (token.startsWith("<!--") || token.startsWith("<?xml")) continue;
    if (!token.startsWith("<")) {
      require(stack.length || !token.trim(), "text outside XML root");
      if (stack.length) stack.at(-1).text += token;
      require(!/&(?!amp;|lt;|gt;|quot;|apos;)/.test(token), "invalid XML entity");
      continue;
    }
    if (token.startsWith("</")) {
      require(stack.pop()?.name === token.slice(2, -1), "mismatched XML element");
      continue;
    }
    const [, name, rest] = /^<([\w:.-]+)([\s\S]*?)\/?>$/.exec(token) ?? [];
    require(name, "invalid XML element");
    const attrs = {};
    const remaining = rest.replace(/\s+([\w:.-]+)=("[^"<]*"|'[^'<]*')/g, (_, key, value) => {
      require(!(key in attrs), "duplicate XML attribute");
      attrs[key] = value.slice(1, -1);
      return "";
    });
    require(!remaining.trim() &&
      !/&(?!amp;|lt;|gt;|quot;|apos;)/.test(rest), "invalid XML attribute");
    if (!stack.length) roots++;
    const element = { name, attrs, text: "" };
    elements.push(element);
    if (!token.endsWith("/>")) stack.push(element);
  }
  require(!stack.length && roots === 1, "invalid XML root");
  return elements;
}
function checkManifest() {
  const elements = xml(read("excel/manifest.xml"));
  const value = (name) => elements.find((e) => e.name === name)?.text;
  require(/^[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$/i.test(
    value("Id") ?? "",
  ), "manifest Id must be a GUID");
  require(value("Version") ===
    JSON.parse(read("excel/package.json")).version + ".0", "manifest Version differs");
  require(elements.some(
    (e) =>
      e.name === "bt:String" &&
      e.attrs.id === "Functions.Namespace" &&
      e.attrs.DefaultValue === "PHYSSTATS",
  ), "manifest namespace must be PHYSSTATS");
  const resources = elements.filter((e) => e.name === "bt:Url");
  const written = [...assets, ...scripts];
  for (const e of elements) {
    for (const [key, value] of Object.entries(e.attrs)) {
      if (key === "resid")
        require(elements.some((r) => r.attrs.id === value), `missing resource ${value}`);
      if ((key === "DefaultValue" || key === "Override") && value.startsWith("https:")) {
        const url = new URL(value);
        require(url.origin === "https://localhost:3000" &&
          !url.search &&
          !url.hash &&
          written.includes(url.pathname.slice(1)), `missing build resource ${value}`);
      }
    }
  }
  require(resources.length >= 3, "missing manifest resources");
  for (const path of assets) require(existsSync(join(root, path)), `missing manifest file ${path}`);
  for (const path of scripts)
    require(existsSync(join(root, path.replace(/\.js$/, ".ts"))), `missing source ${path}`);
}
function build(out) {
  require(out, "build requires an output directory");
  functionsJson(true);
  checkManifest();
  const dest = resolve(out);
  execFileSync(
    "tsc",
    [
      "-p",
      join(root, "excel/tsconfig.json"),
      "--noEmit",
      "false",
      "--rootDir",
      root,
      "--outDir",
      dest,
    ],
    { stdio: "inherit" },
  );
  for (const path of [...assets, "wasm/js/phys-stats.js"]) {
    mkdirSync(dirname(join(dest, path)), { recursive: true });
    copyFileSync(join(root, path), join(dest, path));
  }
  const wasm = join(root, "target/wasm/ricemath_phys_stats_wasm.wasm");
  if (existsSync(wasm)) copyFileSync(wasm, join(dest, "excel/src/ricemath_phys_stats_wasm.wasm"));
  else console.log("SKIPPED: wasm module is not built");
}
try {
  const [command, arg, ...extra] = process.argv.slice(2);
  require(!extra.length, "too many arguments");
  if (command === "functions-json" && (!arg || arg === "--check")) functionsJson(arg === "--check");
  else if (command === "check-manifest" && !arg) checkManifest();
  else if (command === "build") build(arg);
  else throw new Error("usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
