import { createRequire } from "node:module";
import { homedir } from "node:os";
import { join } from "node:path";

const tools = process.env.RICEMATH_JS_TOOLS ?? join(homedir(), ".local/share/ricemath-js-tools");
const req = createRequire(join(tools, "package.json"));
const tseslint = req("typescript-eslint");
// Load TypeScript and Node types from the same prefix as the lint tools.
const ts = req("typescript");

const configDir = import.meta.dirname;
const { config, error } = ts.readConfigFile(join(configDir, "tsconfig.json"), ts.sys.readFile);
if (error) throw new Error(ts.flattenDiagnosticMessageText(error.messageText, "\n"));
const parsed = ts.parseJsonConfigFileContent(config, ts.sys, configDir, {
  types: ["node"],
  typeRoots: [join(tools, "node_modules/@types")],
});
if (parsed.errors.length > 0) {
  throw new Error(
    ts.formatDiagnosticsWithColorAndContext(parsed.errors, ts.createCompilerHost({})),
  );
}
const program = ts.createProgram({
  rootNames: [...parsed.fileNames, ...ts.sys.readDirectory(join(configDir, "tests"), [".ts"])],
  options: parsed.options,
});

export default tseslint.config(
  ...tseslint.configs.strictTypeChecked,
  ...tseslint.configs.stylisticTypeChecked,
  {
    basePath: configDir,
    files: ["src/**/*.ts", "tests/**/*.ts"],
    languageOptions: {
      parserOptions: {
        programs: [program],
        tsconfigRootDir: configDir,
      },
    },
    rules: {
      "no-warning-comments": "error",
      "@typescript-eslint/explicit-function-return-type": "error",
      "max-lines-per-function": ["error", 80],
      complexity: ["error", 20],
    },
  },
);
