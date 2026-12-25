# WebAssembly module and JavaScript wrapper

## Not available yet

The module and the add-in call the C library, and the C library does not have these ten functions yet, so they are not available here: `beta_cdf`, `beta_quantile`, `fraction_interval_bayes`, `fraction_median_bayes`, `fraction_interval_exact`, `fraction_interval_wilson`, `cash`, `cstat`, `cstat_expected` and `wstat`. They are available in Rust, Go and Ada.

## Status
| Part | Scope | Status |
|---|---|---|
| 1 | Module ABI and 30 functions | done |
| 2 | JavaScript wrapper | done |
| 3 | Gate types check and fixture replay | done |
| 4 | Wrapper guide and example | done |

## Install from npm

Install the package from npm with:

```sh
npm install @ricemath/phys-stats
```

Use Node 22 or later. The package is an ES module. It holds the `.wasm` file.
The npm page is https://www.npmjs.com/package/@ricemath/phys-stats.
The source is https://github.com/ricemath/ricemath-phys-stats.

## Build from source

The owner installs the target once with `rustup target add wasm32-unknown-unknown`.
From the repository root, build with:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-phys-stats-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_phys_stats_wasm.wasm`.
The target and the locked dependencies must already be installed for the offline build.

## Use from Node

Use Node 22 or later. From the repository root, run the checked example with:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_phys_stats_wasm.wasm
```

In an ES module at the repository root, load the bytes and call the wrapper:

```js
import { readFile } from 'node:fs/promises';
import { load, PhysStatsError } from './wasm/js/phys-stats.js';

const m = await load(await readFile(
  'target/wasm32-unknown-unknown/release/ricemath_phys_stats_wasm.wasm',
));
console.log(m.f64.normalSf(1.3), m.f64.pValueFromQ(4.1));
try {
  m.f64.poissonPmf(3, Number.NaN);
} catch (error) {
  if (!(error instanceof PhysStatsError)) throw error;
  console.log(error.status, error.code, error.input, error.reason);
}
```

Use `m.f32` for single precision. Named members return a number or the named
result objects listed below; `call(name, args)` returns an array in ABI order.

## Rules

- Use one instance per thread. Calls share the instance's argument, result and
  error storage; finish reading a result before the next call and do not reenter it.
- The module import list is empty: no WASI, JavaScript functions or imported memory
  are needed. The wrapper itself has no imports and performs no network requests.
- `f32` calls round floating inputs to f32 in the module, compute in f32, then
  widen results to JavaScript numbers. Counts must be exact nonnegative integers.
- The ABI accepts at most 16,777,216 argument values; exceeding this value limit
  returns `bad_call` (status 100). Each function also checks its argument count
  and the core's input ranges, including counts at most 1,000,000 and Poisson
  means at most 10,000,000. See the [function guide](guide/index.md) for ranges.
- A core or transport failure throws `PhysStatsError` with `status`, `code`,
  `input` and `reason`. A panic is a `WebAssembly.RuntimeError`.
- The package `@ricemath/phys-stats` is for npm. To use the files from this checkout,
  use the locally built module.

## Module ABI
Build with `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-phys-stats-wasm`. The artifact is `target/wasm32-unknown-unknown/release/ricemath_phys_stats_wasm.wasm`. It needs no imports and exports its linear `memory`. No wasm-bindgen is used.
All names below have the prefix `rm_physstats_wasm_`. Exports: `args(count: u32) -> u32`, `call(function: u32) -> i32`, `call_f32(function: u32) -> i32`, `result_ptr() -> u32`, `result_len() -> u32`, `error_ptr() -> u32`, `function_count() -> u32`, `function_name(function: u32) -> u32`, `status_name(status: i32) -> u32`, `version() -> u32`. Addresses are byte offsets; lengths count f64 elements. Names and version are static zero-terminated UTF-8; an unknown function name returns address zero.
Call order: call `args(count)`, check its address for zero, then write arguments through a `Float64Array`. Call `call(number)` or `call_f32(number)`, check status, then read `result_len()` f64 values at `result_ptr()`. The f32 call rounds float arguments to f32 and widens results to f64; integer arguments remain exact. Recreate JavaScript views after any export that may grow memory. Copy results before another call or allocation. Empty lists must not be dereferenced. State belongs to the current thread/module instance; calls must not overlap.
Status is 0 on success, the [C API code](c-api.md#return-codes-and-error-details) on core failure, or `RM_PHYSSTATS_WASM_BAD_CALL = 100` (`bad_call`) for an unknown number, wrong count, malformed integer, or more than 16777216 arguments. Count arguments must be finite integral uint32 values; core domain checks still apply. Every failed call empties results. `args` zeros its buffer and clears results and details; oversized allocation requests return zero and set status 100 in details.
`error_ptr()` addresses the C `RmPhysstatsErrorDetail` record, 208 bytes, aligned to 8. Little-endian offsets: `code` i32 at 0; `set` u32 at 4; `expected`, `found`, `index` u64 at 8, 16, 24; `expected_value`, `found_value` f64 at 32, 40; `field` UTF-8 char[32] at 48; `reason` UTF-8 char[128] at 80. Fields and masks follow the C API. Success zeros every field; failure replaces the whole record. Details remain valid until the next call or `args`. `status_name` uses the C low-byte kind, with 100 named `bad_call`.
Function numbers follow the C export declaration order. All arguments and results below occupy f64 slots, including counts. Array results keep core order; the current functions have no slice arguments or result structs. The ABI has no length prefixes for these fixed argument lists.

| Number | Function | Arguments | Results |
|---|---|---|---|
| 0 | `asimov_discovery_z` | s, b | value |
| 1 | `asimov_discovery_z_unc` | s, b, sigma_b | value |
| 2 | `asimov_exclusion_z` | s, b | value |
| 3 | `normal_sf` | z | value |
| 4 | `normal_cdf` | z | value |
| 5 | `z_from_p` | p | value |
| 6 | `p_value_from_q` | q | p, z |
| 7 | `p_value_q_tilde` | q, mu_over_sigma | p, z |
| 8 | `cls_from_q` | q, q_asimov | value |
| 9 | `expected_cls_limit` | sigma, cl, n_sigma | value |
| 10 | `gross_vitells_p_global` | q, n_ref, q_ref | value |
| 11 | `trials_factor` | q, n_ref, q_ref | value |
| 12 | `sidak_p_global` | p_local, trials | value |
| 13 | `li_ma_z` | n_on, n_off, alpha | value |
| 14 | `onoff_profile_b` | n_on, n_off, tau, s | value |
| 15 | `onoff_q` | n_on, n_off, tau, s | value |
| 16 | `poisson_pmf` | n, mu | value |
| 17 | `poisson_cdf` | n, mu | value |
| 18 | `poisson_sf` | n, mu | value |
| 19 | `cls_values` | n, s, b | cls_sb, cls_b, cls |
| 20 | `cls_upper_limit` | n, b, cl | value |
| 21 | `cls_expected_limits` | b, cl | minus_2, minus_1, median, plus_1, plus_2 |
| 22 | `discovery_p_value` | n, b | p, z |
| 23 | `lr_discovery_z` | n, b | value |
| 24 | `discovery_count` | b, z | n |
| 25 | `fc_acceptance` | mu, b, cl | n_min, n_max |
| 26 | `fc_interval` | n, b, cl, step, mu_max | mu_min, mu_max |
| 27 | `upper_limit` | n, cl | value |
| 28 | `lower_limit` | n, cl | value |
| 29 | `central_interval` | n, cl | mu_min, mu_max |
| 45 | `count_ratio_interval` | a, b, exposure_a, exposure_b, cl, method, prior_a, prior_b | low, high, has_high |
| 46 | `hardness_ratio_interval` | hard, soft, exposure_hard, exposure_soft, cl, method, prior_a, prior_b | low, high |

The method of numbers 45 and 46 is 0 (exact), 1 (Wilson) or 2 (Bayes, with the two priors; they are ignored for the others). For number 45, `has_high` is 0 when the upper limit does not exist, and `high` is then NaN. The JavaScript wrapper turns this into `high: null` in `countRatioInterval(a, b, exposureA, exposureB, cl, method)`; `hardnessRatioInterval` gives the upper limit 1 in that case.

## JavaScript wrapper
`wasm/js/phys-stats.js` is an ES module for Node 22 and browsers. It has no import and no network use, and it computes nothing: every number comes from the module. Types are in `wasm/js/phys-stats.d.ts`; `wasm/js/package.json` names the package `@ricemath/phys-stats` (private).

Exports: `STATUS` (frozen: `OK: 0`, `BAD_CALL: 100`), `PhysStatsError`, and `load(source)`. `PhysStatsError` has `status` (full call status), `code` (status kind name), `input` (the detail field) and `reason`. `load` takes an `ArrayBuffer`, a typed array or a `WebAssembly.Module` and returns `version`, `exports`, `functionNames`, `f64` and `f32`. A function number is the index of its name in `functionNames`.

Each precision object has `call(name, args)`, which returns the raw result list and throws status 100 for an unknown name without a call, and one camelCase member per function from one table. A function with one result returns a number. A function with a list result returns a frozen object with these fields:

| Member | Function | Result |
|---|---|---|
| all other members, for example `normalSf` | the snake_case name of the same function | number |
| `pValueFromQ`, `pValueQTilde`, `discoveryPValue` | `p_value_from_q`, `p_value_q_tilde`, `discovery_p_value` | `{ p, z }` |
| `clsValues` | `cls_values` | `{ cls_sb, cls_b, cls }` |
| `clsExpectedLimits` | `cls_expected_limits` | `{ minus_2, minus_1, median, plus_1, plus_2 }` |
| `fcAcceptance` | `fc_acceptance` | `{ n_min, n_max }` |
| `fcInterval`, `centralInterval` | `fc_interval`, `central_interval` | `{ mu_min, mu_max }` |


## Measured inputs

Plain calls do not change: signatures, errors, result types and result bits stay as above. The wrapper also accepts `{ value, stdDev }` records for real inputs, under the same member names. It looks for records only after the plain path meets a value that is not a number.

| Plain call | Call with a measured input |
|---|---|
| `m.f64.asimovDiscoveryZ(10, 3)` | `m.f64.asimovDiscoveryZ({ value: 10, stdDev: 1 }, { value: 3, stdDev: 0.3 })` |

The module call `rm_physstats_wasm_call_u` (and `_f32`) takes the counts, then a value and a deviation for each real input, in the argument area. Each output adds value, deviation, a note (`-1` none, an input position for `near_limit`, `-2` unavailable) and the gradient to the result list. The reason of an unavailable output is read with `rm_physstats_wasm_reason_ptr` and `rm_physstats_wasm_reason_len`. The status kinds 6, 7 and 8 are `bad_std_dev`, `bad_correlation` and `unavailable`. All formulas stay in the Rust core.

The result has `value`, `stdDev`, `gradient`, `warnings` and `unavailable`. The inputs are treated as independent: `stdDev` is the square root of the sum of `(gradient[i] * stdDev[i])**2`. For correlated inputs use `gradient` with your own covariance, `variance = g^T C g`; the [package README](../wasm/js/README.md) has an example. A `near_limit` warning is in `warnings` and goes to `console.warn`. Outputs lost at a seam are `null`, with a reason in `unavailable`; if all are lost the call throws. RiceMath `Uncertain` objects are rejected, because their correlations would be lost. `discoveryCount` and `fcAcceptance` have integer results and no measured form.

## Tests and proof of equal bits

`tools/gate.sh` builds the release module and copies it to `target/wasm/` when
Node and `wasm32-unknown-unknown` are installed. Otherwise the step prints
`SKIPPED:` with the missing prerequisite and the gate continues.

`wasm/tests/check-types.mjs` compares JavaScript value exports with runtime exports
and declarations in both directions. It compares `Functions`, plus `Precision.call`,
with both precision objects and checks that the package is private with no dependencies.

`wasm/examples/fixture_results.rs` includes the generated f64 and f32 fixtures and
calls the native dispatcher for every row, including repeated result components.
It rejects an unexpected success, core error or transport error. Its tab-separated
stream has columns `R`, precision, function number, case with component index,
argument bits, result bits, full status, and detail field (`-` when absent).
Lists use commas; every number is encoded as 16 lowercase hexadecimal digits of
its f64 slot, including widened f32 results. The last line is `END <count>`.
This stream is also suitable for other language replays.

`wasm/tests/replay.mjs` rejects module imports and calls every stream row through
`load` and `call`, comparing result bits (including NaNs), full status and detail
field. It checks the END count and coverage of every function in both precisions,
prints at most 20 differences, and exits unsuccessfully on a mismatch. It also
compares `asimovDiscoveryZ`, `pValueFromQ` and `clsExpectedLimits` with raw calls
in each precision. Success prints `wasm replay: 1049 fixture rows with equal bits`
(532 f64 rows and 517 f32 rows). These checks prove agreement with the native
build; the core fixture tests separately check oracle accuracy.

## Example

[`wasm/js/example.mjs`](../wasm/js/example.mjs) reads the module path from its
first command-line argument. It prints five members from different numerical
modules, including a structured result and an f32 result, then a deliberate
zero-background error. Every numerical result comes from the module.

The gate runs this script and compares its output with the block below. It skips
this check when Node or the WebAssembly target is missing.

<!-- expected output of wasm/js/example.mjs -->
```text
normalSf(3) = 0.001349898031630093
asimovDiscoveryZ(10, 100) = 0.9839916447569407
poissonPmf(10, 3.2) = 0.0012647200634353668
discoveryPValue(10, 3.2) = {"p":0.0017618878681846266,"z":2.9179174945057804}
sidakPGlobal f32(0.01, 5) = 0.04900994896888733
error: status=513 code=invalid_input input=b reason=must be above 0
```
