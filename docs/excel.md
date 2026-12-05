# Excel Office.js add-in

## Status

The private `excel/` add-in exposes all 30 numerical functions through Office.js
custom functions. Nothing is published to AppSource or npm. The native Excel XLL
chain follows this Office.js chain; it is a separate binding.

## Functions

Use the namespace `PHYSSTATS`, for example `=PHYSSTATS.NORMAL_SF(3)`.
All calculations use double precision (`f64`) through the WebAssembly wrapper.
Probabilities and confidence levels are dimensionless; Gaussian significances
are in standard deviations. Event counts are whole numbers from 0 to 1,000,000.
All inputs must be finite unless the table explicitly allows infinity.
A Poisson mean is at most 10,000,000, including combined signal and background
means where checked by the core. Signal and background inputs are expected
counts, not measured rates. Ranges below include both endpoints when shown as
`[a, b]`; parentheses exclude endpoints. Rust names are root crate exports.

| Excel name (id) | Arguments, units and ranges | Rust function |
|---|---|---|
| `PHYSSTATS.ASIMOV_DISCOVERY_Z` | s ≥ 0, b > 0 (events) | `asimov_discovery_z` |
| `PHYSSTATS.ASIMOV_DISCOVERY_Z_UNC` | s ≥ 0, b > 0, sigmaB ≥ 0 (events; sigmaB is absolute uncertainty) | `asimov_discovery_z_unc` |
| `PHYSSTATS.ASIMOV_EXCLUSION_Z` | s ≥ 0, b > 0 (events) | `asimov_exclusion_z` |
| `PHYSSTATS.NORMAL_SF` | z in standard deviations, ±infinity allowed; no NaN | `normal_sf` |
| `PHYSSTATS.NORMAL_CDF` | z in standard deviations, ±infinity allowed; no NaN | `normal_cdf` |
| `PHYSSTATS.Z_FROM_P` | p in (0, 1) (upper-tail probability) | `z_from_p` |
| `PHYSSTATS.P_VALUE_FROM_Q` | q ≥ 0 (dimensionless) | `p_value_from_q` |
| `PHYSSTATS.P_VALUE_Q_TILDE` | q ≥ 0, muOverSigma > 0 (dimensionless) | `p_value_q_tilde` |
| `PHYSSTATS.CLS_FROM_Q` | q ≥ 0, qAsimov ≥ 0 (dimensionless) | `cls_from_q` |
| `PHYSSTATS.EXPECTED_CLS_LIMIT` | sigma > 0 (signal-strength units), cl in (0, 1), nSigma finite (standard deviations) | `expected_cls_limit` |
| `PHYSSTATS.GROSS_VITELLS_P_GLOBAL` | q ≥ 0, nRef ≥ 0 (mean upcrossings), qRef ≥ 0 (dimensionless levels) | `gross_vitells_p_global` |
| `PHYSSTATS.TRIALS_FACTOR` | q ≥ 0, nRef ≥ 0 (mean upcrossings), qRef ≥ 0 (dimensionless levels) | `trials_factor` |
| `PHYSSTATS.SIDAK_P_GLOBAL` | pLocal in [0, 1], trials ≥ 1 (dimensionless; trials may be noninteger) | `sidak_p_global` |
| `PHYSSTATS.LI_MA_Z` | nOn, nOff (event counts); alpha > 0 (on/off exposure ratio) | `li_ma_z` |
| `PHYSSTATS.ONOFF_PROFILE_B` | nOn, nOff (event counts); tau > 0 (off/on exposure ratio); s ≥ 0 (events) | `onoff_profile_b` |
| `PHYSSTATS.ONOFF_Q` | nOn, nOff (event counts); tau > 0 (off/on exposure ratio); s ≥ 0 (events) | `onoff_q` |
| `PHYSSTATS.POISSON_PMF` | n (event count), mu in [0, 10,000,000] (events) | `poisson_pmf` |
| `PHYSSTATS.POISSON_CDF` | n (event count), mu in [0, 10,000,000] (events) | `poisson_cdf` |
| `PHYSSTATS.POISSON_SF` | n (event count), mu in [0, 10,000,000] (events) | `poisson_sf` |
| `PHYSSTATS.CLS_VALUES` | n (event count); s, b ≥ 0, s + b ≤ 10,000,000 (events) | `cls_values` |
| `PHYSSTATS.CLS_UPPER_LIMIT` | n (event count), b in [0, 10,000,000] (events), cl in (0, 1) | `cls_upper_limit` |
| `PHYSSTATS.CLS_EXPECTED_LIMITS` | b in (0, 10,000,000] (events), cl in (0, 1) | `cls_expected_limits` |
| `PHYSSTATS.DISCOVERY_P_VALUE` | n in [1, 1,000,000] (event count), b in (0, 10,000,000] (events) | `discovery_p_value` |
| `PHYSSTATS.LR_DISCOVERY_Z` | n (event count), b in (0, 10,000,000] (events) | `lr_discovery_z` |
| `PHYSSTATS.DISCOVERY_COUNT` | b in (0, 10,000,000] (events), z > 0 (standard deviations) | `discovery_count` |
| `PHYSSTATS.FC_ACCEPTANCE` | mu, b ≥ 0, mu + b ≤ 10,000,000 (events); cl in (0, 1) | `fc_acceptance` |
| `PHYSSTATS.FC_INTERVAL` | n (event count), b in [0, 10,000,000], cl in (0, 1), step > 0, muMax ≥ 0 (means and step in events); muMax / step ≤ 1,000,000 | `fc_interval` |
| `PHYSSTATS.UPPER_LIMIT` | n (event count), cl in (0, 1) | `upper_limit` |
| `PHYSSTATS.LOWER_LIMIT` | n (event count), cl in (0, 1) | `lower_limit` |
| `PHYSSTATS.CENTRAL_INTERVAL` | n (event count), cl in (0, 1) | `central_interval` |

`POISSON_SF(n, mu)` returns **P(N ≥ n)**, including n. `POISSON_CDF` returns
P(N ≤ n), and `POISSON_PMF` returns P(N = n).

Scalar functions return one cell. These functions spill one row, from left to right:

| Function id | Columns (units) |
|---|---|
| `P_VALUE_FROM_Q`, `P_VALUE_Q_TILDE`, `DISCOVERY_P_VALUE` | p (probability), z (standard deviations) |
| `CLS_VALUES` | cls_sb, cls_b, cls (dimensionless) |
| `CLS_EXPECTED_LIMITS` | minus_2, minus_1, median, plus_1, plus_2 (signal events) |
| `FC_ACCEPTANCE` | n_min, n_max (event counts) |
| `FC_INTERVAL`, `CENTRAL_INTERVAL` | mu_min, mu_max (events) |

`UPPER_LIMIT`, `LOWER_LIMIT` and the CLs limits return events;
`EXPECTED_CLS_LIMIT` returns the same units as sigma. `ONOFF_PROFILE_B` returns
background events, `ONOFF_Q` returns a dimensionless statistic, and
`DISCOVERY_COUNT` returns an event count. Feldman-Cousins intervals use the caller's
grid, so step controls their resolution. See the [function guide](guide/index.md)
for the mathematical definitions and numerical limits.

## Errors

| Failure | Excel cell | Hover message |
|---|---|---|
| Core `invalid_input` | `#NUM!` | Core input name and reason, for example `b: must be above 0` |
| Core `no_value` | `#NUM!` | Core field (possibly empty), a colon, and the numerical reason |
| Other `PhysStatsError`, including malformed integer transport arguments | `#VALUE!` | Wrapper error message |

Hover over an error cell to read the message supplied by `CustomFunctions.Error`.
The engine type also reserves `#N/A`; no current core error maps to it. Unexpected
JavaScript exceptions pass through, and initialization failures are reported to
the runtime console. A missing engine or a failed wasm fetch is not a mapped
numerical error.

## How it works

`excel/src/functions.html` is the shared runtime page. It loads Office.js and
`register.js`, waits for Office readiness, fetches the wasm module, calls
`setEngine`, installs the Excel error factory and associates every function id.
The manifest supplies namespace `PHYSSTATS` and links the page, script and metadata.

`excel/tools/addin.mjs functions-json` generates `excel/generated/functions.json`
from the JSDoc in `excel/src/functions.ts`; `functions-json --check` checks it without
writing. The metadata provides function and parameter descriptions for Excel.
The TypeScript functions call the private JavaScript wrapper's `f64` members;
all statistics run in the Rust wasm module, using the core crate's libm math.
Structured wrapper results become one-row arrays. There is no JavaScript
reimplementation of the statistics and no runtime npm dependency.

## Build and sideload

These are **owner steps**, not sideload operations run by the gate. Use an Excel
host that supports custom functions and SharedRuntime 1.1. The manifest's
`https://localhost:3000` URLs are placeholders for local development; no service
is deployed by this repository.

1. Install the Rust wasm target and build the module as described in
   [docs/wasm.md](wasm.md). Copy the resulting module to
   `target/wasm/ricemath_phys_stats_wasm.wasm` (the gate also builds and copies it).
2. With `tsc` on PATH, run from the repository root:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

   The build checks metadata and the manifest, compiles TypeScript and preserves
   the `excel/` and `wasm/js/` layout. Verify that
   `target/excel/dist/excel/src/ricemath_phys_stats_wasm.wasm` exists: a build
   without the input module prints a skip and cannot calculate in Excel.
3. Serve `target/excel/dist` over HTTPS on `localhost:3000` with a locally trusted
   certificate, preserving those paths. Office.js loads from its hosted URL.
4. In Excel, use **Insert > Add-ins > Upload My Add-in** and select
   `target/excel/dist/excel/manifest.xml`. Host menus and sideload availability
   depend on the Excel installation and organization policy.
5. Enter `=PHYSSTATS.NORMAL_SF(3)` in a cell. Leave adjacent columns empty for
   functions with spilled results.

The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml`
command is an additional owner check. The offline gate runs the repository's
local manifest checker; it does not contact that online validator or sideload
Excel. Publishing and deployment remain owner operations.

## Lint and tests

Install the host tools outside the checkout (owner setup):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

The gate adds that prefix's `node_modules/.bin` to PATH; `RICEMATH_JS_TOOLS`
can select another prefix. Run `nice -n 10 tools/gate.sh` from the checkout.
Its Excel steps are:

- Check generated `functions.json` against JSDoc.
- Run strict TypeScript checks with no emit, including tests when Node types exist.
- Run typescript-eslint strict checks on source and tests, check exception syntax,
  and run Prettier on every file under `excel/`.
- Check the manifest locally, including namespace, version, HTTPS URLs and resources.
- Run every `excel/tests/*.test.ts` under Node with type stripping and the built
  wasm module. No Excel host is needed. Tests replay native f64 fixture results,
  check dispatch and errors, metadata, runtime registrations and the build.
- Build the add-in into `target/excel/dist`.

An ESLint exception must use `// eslint-disable-next-line <rule> -- <reason>`.
The TypeScript is erasable; no runtime package installation occurs in the gate.
`docs.test.ts` also runs the example, checks the output line by line against this
guide, verifies the source block and every function id, and proves that an edited
output line fails with its document line number. Each new test runs under one minute.

## Example

From the repository root with Node 22 or later, run:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_phys_stats_wasm.wasm
```

The first argument is the module path. This table shows five formulas from
different modules with 12 significant digits, then two deliberate error cells.
`|` separates adjacent spilled cells. Error text follows the cell code to show
what the user reads on hover. Node uses the engine's default error factory to
render that code and message; Excel installs `CustomFunctions.Error` instead.

<!-- expected output of excel/examples/example.ts -->
```text
=PHYSSTATS.NORMAL_SF(3) = 0.00134989803163
=PHYSSTATS.ASIMOV_DISCOVERY_Z(10,100) = 0.983991644757
=PHYSSTATS.POISSON_PMF(10,3.2) = 0.00126472006344
=PHYSSTATS.DISCOVERY_P_VALUE(10,3.2) = 0.00176188786818 | 2.91791749451
=PHYSSTATS.SIDAK_P_GLOBAL(0.01,5) = 0.0490099501000
=PHYSSTATS.ASIMOV_DISCOVERY_Z(1,0) = #NUM! b: must be above 0
=PHYSSTATS.POISSON_PMF(1.5,3.2) = #VALUE! bad_call: : count must be integral
```

The complete checked source:

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/phys-stats.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("usage: node excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(path)));

function cell(formula: string, evaluate: () => number | number[][]): void {
  try {
    const value = evaluate();
    const text =
      typeof value === "number"
        ? value.toPrecision(12)
        : value
            .map((row: number[]): string =>
              row.map((n: number): string => n.toPrecision(12)).join(" | "),
            )
            .join("; ");
    console.log(`${formula} = ${text}`);
  } catch (error) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!/.test(error.message)) throw error;
    console.log(`${formula} = ${error.message}`);
  }
}

cell("=PHYSSTATS.NORMAL_SF(3)", (): number => functions.normalSf(3));
cell("=PHYSSTATS.ASIMOV_DISCOVERY_Z(10,100)", (): number => functions.asimovDiscoveryZ(10, 100));
cell("=PHYSSTATS.POISSON_PMF(10,3.2)", (): number => functions.poissonPmf(10, 3.2));
cell("=PHYSSTATS.DISCOVERY_P_VALUE(10,3.2)", (): number[][] => functions.discoveryPValue(10, 3.2));
cell("=PHYSSTATS.SIDAK_P_GLOBAL(0.01,5)", (): number => functions.sidakPGlobal(0.01, 5));
cell("=PHYSSTATS.ASIMOV_DISCOVERY_Z(1,0)", (): number => functions.asimovDiscoveryZ(1, 0));
cell("=PHYSSTATS.POISSON_PMF(1.5,3.2)", (): number => functions.poissonPmf(1.5, 3.2));
```
