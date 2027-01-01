# Excel XLL

This add-in provides statistics functions as Excel formulas.

## Install

This private add-in supports **64-bit Excel for Windows only**. It is not
published. The XLL is never code-signed.

### Build

Build from the checkout root with mingw-w64 and the Rust
`x86_64-pc-windows-gnu` target:

```sh
mkdir -p target/xll
XLL_TARGET=x86_64-pc-windows-gnu
XLL_CC=x86_64-w64-mingw32-gcc
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
cargo build --offline --locked -j 2 --release --target "$XLL_TARGET" -p ricemath-phys-stats-capi
XLL_NATIVE_OUTPUT=$(cargo rustc --offline --locked -j 2 --release --target "$XLL_TARGET" -p ricemath-phys-stats-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1)
NATIVE=$(printf '%s\n' "$XLL_NATIVE_OUTPUT" | sed -n 's/.*native-static-libs: //p' | tail -n 1)
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_phys_stats_capi.a"
$XLL_CC $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_physstats.xll
$XLL_CC $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
node excel-xll/tests/check-imports.mjs target/xll/ricemath_physstats.xll
```

The output is `target/xll/ricemath_physstats.xll`; compiler support is linked
statically, so no MinGW runtime DLL needs to be installed alongside the XLL.
Keep the XLL and its C static library from the same build together when testing.

### Install and unblock

1. Copy `ricemath_physstats.xll` to a trusted folder on the Windows machine.
2. For a downloaded file, right-click the XLL, select **Properties**, tick
   **Unblock**, and select **Apply**, then **OK**. If Unblock is absent, Windows
   has not exposed that flag for this file. Unblock before adding it to Excel.
3. In 64-bit Excel, select **File > Options > Add-ins**. Choose **Excel Add-ins**
   in the Manage list, select **Go > Browse**, and select the copied XLL.
   Enable its checkbox and select **OK**.
4. Try `=PHYSSTATS.NORMAL_SF(3)` in a worksheet.

Windows SmartScreen or Excel may warn about an unsigned add-in. The XLL is
never signed.
Only unblock a file whose origin you trust. Follow local policy if Excel still
blocks the add-in, and use the Office.js route where the XLL is not permitted.

## Which route

The [Office.js add-in](excel.md) serves Excel on the web, Mac and Windows where
Office.js custom functions are available. The XLL runs in Windows desktop Excel,
requires no web server and avoids the JavaScript/WebAssembly dispatch overhead;
it is the faster route for large sheets. Both routes register the same names,
`PHYSSTATS.<ID>`. Load only one route at a time to avoid name collisions.

## Functions

All calculations use double precision through the unsuffixed C entry points.
Arguments below are in call order (the registration dialog labels them a to e).
Probabilities, confidence levels and likelihood statistics are dimensionless;
significances are Gaussian standard deviations. Means and uncertainties are in
events, not rates. Counts are whole numbers from 0 to 1,000,000, and Poisson
means are at most 10,000,000. Inputs must be finite unless stated otherwise.
See the [C API](c-api.md) and [Rust specifications](../spec/) for exact domains.
The C function column omits its output pointer and optional error detail pointer.

| Excel name (id) | Arguments, units and ranges | C function |
|---|---|---|
| `PHYSSTATS.ASIMOV_DISCOVERY_Z` | s ≥ 0, b > 0 (events) | `rm_physstats_asimov_discovery_z` |
| `PHYSSTATS.ASIMOV_DISCOVERY_Z_UNC` | s ≥ 0, b > 0, sigmaB ≥ 0 (events; sigmaB is absolute uncertainty) | `rm_physstats_asimov_discovery_z_unc` |
| `PHYSSTATS.ASIMOV_EXCLUSION_Z` | s ≥ 0, b > 0 (events) | `rm_physstats_asimov_exclusion_z` |
| `PHYSSTATS.NORMAL_SF` | z in standard deviations, ±infinity allowed; no NaN | `rm_physstats_normal_sf` |
| `PHYSSTATS.NORMAL_CDF` | z in standard deviations, ±infinity allowed; no NaN | `rm_physstats_normal_cdf` |
| `PHYSSTATS.Z_FROM_P` | p in (0, 1) (upper-tail probability) | `rm_physstats_z_from_p` |
| `PHYSSTATS.P_VALUE_FROM_Q` | q ≥ 0 (dimensionless) | `rm_physstats_p_value_from_q` |
| `PHYSSTATS.P_VALUE_Q_TILDE` | q ≥ 0, muOverSigma > 0 (dimensionless) | `rm_physstats_p_value_q_tilde` |
| `PHYSSTATS.CLS_FROM_Q` | q ≥ 0, qAsimov ≥ 0 (dimensionless) | `rm_physstats_cls_from_q` |
| `PHYSSTATS.EXPECTED_CLS_LIMIT` | sigma > 0 (signal-strength units), cl in (0, 1), nSigma finite (standard deviations) | `rm_physstats_expected_cls_limit` |
| `PHYSSTATS.GROSS_VITELLS_P_GLOBAL` | q ≥ 0, nRef ≥ 0 (mean upcrossings), qRef ≥ 0 (dimensionless levels) | `rm_physstats_gross_vitells_p_global` |
| `PHYSSTATS.TRIALS_FACTOR` | q ≥ 0, nRef ≥ 0 (mean upcrossings), qRef ≥ 0 (dimensionless levels) | `rm_physstats_trials_factor` |
| `PHYSSTATS.SIDAK_P_GLOBAL` | pLocal in [0, 1], trials ≥ 1 (dimensionless; trials may be noninteger) | `rm_physstats_sidak_p_global` |
| `PHYSSTATS.LI_MA_Z` | nOn, nOff (event counts); alpha > 0 (on/off exposure ratio) | `rm_physstats_li_ma_z` |
| `PHYSSTATS.ONOFF_PROFILE_B` | nOn, nOff (event counts); tau > 0 (off/on exposure ratio); s ≥ 0 (events) | `rm_physstats_onoff_profile_b` |
| `PHYSSTATS.ONOFF_Q` | nOn, nOff (event counts); tau > 0 (off/on exposure ratio); s ≥ 0 (events) | `rm_physstats_onoff_q` |
| `PHYSSTATS.ONOFF_P_BI` | nOn, nOff (event counts); tau > 0 (off/on exposure ratio) | `rm_physstats_onoff_p_bi` |
| `PHYSSTATS.ONOFF_Z_BI` | nOn ≥ 1, nOff (event counts); tau > 0 (off/on exposure ratio) | `rm_physstats_onoff_z_bi` |
| `PHYSSTATS.POISSON_PMF` | n (event count), mu in [0, 10,000,000] (events) | `rm_physstats_poisson_pmf` |
| `PHYSSTATS.POISSON_CDF` | n (event count), mu in [0, 10,000,000] (events) | `rm_physstats_poisson_cdf` |
| `PHYSSTATS.POISSON_SF` | n (event count), mu in [0, 10,000,000] (events) | `rm_physstats_poisson_sf` |
| `PHYSSTATS.CLS_VALUES` | n (event count); s, b ≥ 0, s + b ≤ 10,000,000 (events) | `rm_physstats_cls_values` |
| `PHYSSTATS.CLS_UPPER_LIMIT` | n (event count), b in [0, 10,000,000] (events), cl in (0, 1) | `rm_physstats_cls_upper_limit` |
| `PHYSSTATS.CLS_EXPECTED_LIMITS` | b in (0, 10,000,000] (events), cl in (0, 1) | `rm_physstats_cls_expected_limits` |
| `PHYSSTATS.DISCOVERY_P_VALUE` | n in [1, 1,000,000] (event count), b in (0, 10,000,000] (events) | `rm_physstats_discovery_p_value` |
| `PHYSSTATS.LR_DISCOVERY_Z` | n (event count), b in (0, 10,000,000] (events) | `rm_physstats_lr_discovery_z` |
| `PHYSSTATS.DISCOVERY_COUNT` | b in (0, 10,000,000] (events), z > 0 (standard deviations) | `rm_physstats_discovery_count` |
| `PHYSSTATS.FC_ACCEPTANCE` | mu, b ≥ 0, mu + b ≤ 10,000,000 (events); cl in (0, 1) | `rm_physstats_fc_acceptance` |
| `PHYSSTATS.FC_INTERVAL` | n (event count), b in [0, 10,000,000], cl in (0, 1), step > 0, muMax ≥ 0 (means and step in events); muMax / step ≤ 1,000,000 | `rm_physstats_fc_interval` |
| `PHYSSTATS.UPPER_LIMIT` | n (event count), cl in (0, 1) | `rm_physstats_upper_limit` |
| `PHYSSTATS.LOWER_LIMIT` | n (event count), cl in (0, 1) | `rm_physstats_lower_limit` |
| `PHYSSTATS.CENTRAL_INTERVAL` | n (event count), cl in (0, 1) | `rm_physstats_central_interval` |
| `PHYSSTATS.FC_GAUSS_ACCEPTANCE` | m ≥ 0 (standard deviations), cl in (0, 1); returns [low, high] observations | `rm_physstats_fc_gauss_acceptance` |
| `PHYSSTATS.FC_GAUSS_INTERVAL` | finite x (standard deviations), cl in (0, 1); returns [low, high] nonnegative means | `rm_physstats_fc_gauss_interval` |
| `PHYSSTATS.FC_GAUSS_INTERVAL_SIGMA` | finite x, sigma > 0 (observation units), cl in (0, 1); returns [low, high] means in observation units | `rm_physstats_fc_gauss_interval_sigma` |
| `PHYSSTATS.VERSION` | no arguments; returns the C library version as text | `rm_physstats_version` |
| `PHYSSTATS.BETA_CDF` | x in [0, 1], a > 0, b > 0 (shape parameters) | `rm_physstats_beta_cdf` |
| `PHYSSTATS.BETA_QUANTILE` | p in [0, 1], a > 0, b > 0 (shape parameters) | `rm_physstats_beta_quantile` |
| `PHYSSTATS.FRACTION_INTERVAL_BAYES` | k ≤ n (counts), n ≥ 1, cl in (0, 1), priorA > 0, priorB > 0 | `rm_physstats_fraction_interval_bayes` |
| `PHYSSTATS.FRACTION_MEDIAN_BAYES` | k ≤ n (counts), n ≥ 1, priorA > 0, priorB > 0 | `rm_physstats_fraction_median_bayes` |
| `PHYSSTATS.FRACTION_INTERVAL_EXACT` | k ≤ n (counts), n ≥ 1, cl in (0, 1) | `rm_physstats_fraction_interval_exact` |
| `PHYSSTATS.FRACTION_INTERVAL_WILSON` | k ≤ n (counts), n ≥ 1, cl in (0, 1) | `rm_physstats_fraction_interval_wilson` |
| `PHYSSTATS.COUNT_RATIO_INTERVAL` | a, b (counts, a + b ≥ 1), exposureA, exposureB > 0, cl in (0, 1), method (0 exact, 1 Wilson, 2 Bayes), priorA, priorB > 0 | `rm_physstats_count_ratio_interval` |
| `PHYSSTATS.HARDNESS_RATIO_INTERVAL` | hard, soft (counts, hard + soft ≥ 1), exposureHard, exposureSoft > 0, cl in (0, 1), method, priorA, priorB > 0 | `rm_physstats_hardness_ratio_interval` |

`POISSON_SF(n, mu)` returns **P(N ≥ n)**, including n. `POISSON_CDF` returns
P(N ≤ n), and `POISSON_PMF` returns P(N = n).

The XLL accepts scalar double inputs only. The C functions `cash`, `cstat`,
`cstat_expected` and `wstat` require arrays of counts or model means; the XLL
argument conversion cannot pass those arrays. These exclusions are recorded in
[language coverage](language-coverage.md).

`=PHYSSTATS.VERSION()` returns version text. Scalar functions return one cell. These functions spill one row, from left to right:

| Function id | Columns (units) |
|---|---|
| `P_VALUE_FROM_Q`, `P_VALUE_Q_TILDE`, `DISCOVERY_P_VALUE` | p (probability), z (standard deviations) |
| `CLS_VALUES` | cls_sb, cls_b, cls (dimensionless) |
| `CLS_EXPECTED_LIMITS` | minus_2, minus_1, median, plus_1, plus_2 (signal events) |
| `FC_ACCEPTANCE` | n_min, n_max (event counts) |
| `FC_GAUSS_ACCEPTANCE`, `FC_GAUSS_INTERVAL` | low, high (standard deviations) |
| `FC_GAUSS_INTERVAL_SIGMA` | low, high (observation units) |
| `FC_INTERVAL`, `CENTRAL_INTERVAL` | mu_min, mu_max (events) |
| `COUNT_RATIO_INTERVAL` | low, high (rate ratio); high is the cell error `#N/A` when the upper limit does not exist |
| `HARDNESS_RATIO_INTERVAL` | low, high (from -1 to 1); high is 1 when the rate ratio has no upper limit |

`UPPER_LIMIT`, `LOWER_LIMIT` and the CLs limits return events;
`EXPECTED_CLS_LIMIT` returns the same units as sigma. `ONOFF_PROFILE_B` returns
background events, `ONOFF_Q` returns a dimensionless statistic, and
`DISCOVERY_COUNT` returns an event count. Feldman-Cousins intervals use the caller's
grid, so step controls their resolution. See the [function guide](guide/index.md)
for the mathematical definitions and numerical limits.

There are no enum-valued UDF arguments. For C consumers, the error-kind numbers
are 0 (ok), 1 (invalid_input), 2 (no_value), 3 (null_pointer), 4 (panic), and
5 (unknown_error). These are not extra worksheet functions.

## Uncertainty

This section is for a reader who wants a standard deviation for each input. Every formula above keeps its name, its arguments and its result. Existing formulas do not change.

The same name cannot work for both, because a cell holds one number. So each function that has an uncertain form has a second name with `_U` at the end. The arguments are the inputs in the same order, then one standard deviation for each input in the same order.

Plain formula and uncertain formula side by side:

```text
=PHYSSTATS.ASIMOV_DISCOVERY_Z(10,100) = 0.983991644757
=PHYSSTATS.ASIMOV_DISCOVERY_Z_U(10,100,1,10) = 0.983991644757 | 0.107951818250 |
```

The result of a `_U` formula is a row of three cells: value, std_dev, note; a function with more than one output gives one row for each output. The value has the same bits as the plain result. An empty standard deviation cell counts as 0. A count is exact: its standard deviation cell must be empty or 0, else the cell shows `#NUM!`. The note cell is empty, or has the text of a near_limit warning. An output that is not available has `#N/A` in the first two cells and the reason in the note cell. A refused call (a negative, infinite or not-a-number std_dev, or an input out of range) shows `#NUM!`; an XLL cell error carries no text, so read the reason by calling the function from the C API. `DISCOVERY_COUNT` and `FC_ACCEPTANCE` have whole-number results and no `_U` form.

| Uncertain formula | C function |
|---|---|
| `PHYSSTATS.ASIMOV_DISCOVERY_Z_U` | `rm_phys_stats_asimov_discovery_z_u` |
| `PHYSSTATS.ASIMOV_DISCOVERY_Z_UNC_U` | `rm_phys_stats_asimov_discovery_z_unc_u` |
| `PHYSSTATS.ASIMOV_EXCLUSION_Z_U` | `rm_phys_stats_asimov_exclusion_z_u` |
| `PHYSSTATS.NORMAL_SF_U` | `rm_phys_stats_normal_sf_u` |
| `PHYSSTATS.NORMAL_CDF_U` | `rm_phys_stats_normal_cdf_u` |
| `PHYSSTATS.Z_FROM_P_U` | `rm_phys_stats_z_from_p_u` |
| `PHYSSTATS.CLS_FROM_Q_U` | `rm_phys_stats_cls_from_q_u` |
| `PHYSSTATS.EXPECTED_CLS_LIMIT_U` | `rm_phys_stats_expected_cls_limit_u` |
| `PHYSSTATS.GROSS_VITELLS_P_GLOBAL_U` | `rm_phys_stats_gross_vitells_p_global_u` |
| `PHYSSTATS.TRIALS_FACTOR_U` | `rm_phys_stats_trials_factor_u` |
| `PHYSSTATS.SIDAK_P_GLOBAL_U` | `rm_phys_stats_sidak_p_global_u` |
| `PHYSSTATS.LI_MA_Z_U` | `rm_phys_stats_li_ma_z_u` |
| `PHYSSTATS.ONOFF_PROFILE_B_U` | `rm_phys_stats_onoff_profile_b_u` |
| `PHYSSTATS.ONOFF_Q_U` | `rm_phys_stats_onoff_q_u` |
| `PHYSSTATS.POISSON_PMF_U` | `rm_phys_stats_poisson_pmf_u` |
| `PHYSSTATS.POISSON_CDF_U` | `rm_phys_stats_poisson_cdf_u` |
| `PHYSSTATS.POISSON_SF_U` | `rm_phys_stats_poisson_sf_u` |
| `PHYSSTATS.CLS_UPPER_LIMIT_U` | `rm_phys_stats_cls_upper_limit_u` |
| `PHYSSTATS.LR_DISCOVERY_Z_U` | `rm_phys_stats_lr_discovery_z_u` |
| `PHYSSTATS.UPPER_LIMIT_U` | `rm_phys_stats_upper_limit_u` |
| `PHYSSTATS.LOWER_LIMIT_U` | `rm_phys_stats_lower_limit_u` |
| `PHYSSTATS.P_VALUE_FROM_Q_U` | `rm_phys_stats_p_value_from_q_u` |
| `PHYSSTATS.P_VALUE_Q_TILDE_U` | `rm_phys_stats_p_value_q_tilde_u` |
| `PHYSSTATS.DISCOVERY_P_VALUE_U` | `rm_phys_stats_discovery_p_value_u` |
| `PHYSSTATS.FC_INTERVAL_U` | `rm_phys_stats_fc_interval_u` |
| `PHYSSTATS.CENTRAL_INTERVAL_U` | `rm_phys_stats_central_interval_u` |
| `PHYSSTATS.CLS_VALUES_U` | `rm_phys_stats_cls_values_u` |
| `PHYSSTATS.CLS_EXPECTED_LIMITS_U` | `rm_phys_stats_cls_expected_limits_u` |

## Errors

| Failure | Excel result |
|---|---|
| Invalid core input or no numerical value | `#NUM!` |
| Other C errors (null pointer, panic, unknown error) | `#VALUE!` |

A fractional, negative, nonfinite or out-of-range count returns `#NUM!` from
the XLL's integer conversion or core validation. Excel performs numeric coercion
before calling the UDF; an Excel argument error can therefore occur before the
XLL runs. The XLL returns cell error codes without the Office.js hover messages.
The ABI error numbers are 36 (`#NUM!`) and 15 (`#VALUE!`).

## Example

Enter these formulas in Excel. The last formula shows an error.

<!-- expected output of the XLL harness example -->
```text
=PHYSSTATS.NORMAL_SF(3) = 0.00134989803163
=PHYSSTATS.ASIMOV_DISCOVERY_Z(10,100) = 0.983991644757
=PHYSSTATS.POISSON_PMF(10,3.2) = 0.00126472006344
=PHYSSTATS.ASIMOV_DISCOVERY_Z(1,0) = #NUM!
```

## Technical notes

### Build checks

From the checkout root, run the project gate:

```sh
nice -n 10 tools/gate.sh
```

The XLL steps need mingw-w64 (`x86_64-w64-mingw32-gcc`), the Rust
`x86_64-pc-windows-gnu` target, Node, clang-tidy, cppcheck and wine.
Check that these steps actually run: the gate reports unavailable XLL tools as
skipped. A successful complete gate ends with `GATE GREEN`.

### The declarations

`excel-xll/src/xll_abi.h` contains our own declarations of the small subset of
the public Excel C API reference needed by this binding. They are repository
text under **MIT OR Apache-2.0**, as is the XLL code. No Microsoft SDK file is
in the tree, fetched during the build, or required for the build. The Windows
platform headers come from mingw-w64; they are separate from an Excel SDK.

Compile-time size checks pin 64-bit pointers, `sizeof(XLOPER12) == 32`, and
`offsetof(XLOPER12, xltype) == 24`. The declared union reserves 24 bytes aligned
to 8; the type tag follows it. These checks detect a compiler layout mismatch;
they do not replace testing in Excel. The type tags used are 1 (number),
2 (string), 16 (error), 64 (array), and 2048 (integer).

UDF results use thread-local storage, with one row for array results. Excel must
consume a result before the next call on that thread. The harness copies or
compares each result immediately. The XLL registers its functions as thread
safe and implements add-in open, close and manager-name entry points.

### Lint and tests

The gate uses C11 and `-O2`, with `-Wall -Wextra -Wpedantic -Werror`, conversion,
sign-conversion, shadow, prototype, cast, format, undefined-macro, null-pointer,
double-promotion and variable-length-array warnings, plus `-fanalyzer`.
It runs clang-tidy with `excel-xll/.clang-tidy` (warnings are errors), then
cppcheck with the win64 platform, warning/style/performance/portability checks,
C11 and `--error-exitcode=1`. Exceptions use only
`// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

The harness provides Excel's registration callback, loads the actual XLL and
checks every registration, lifecycle, valid output bits, invalid inputs and
fixture results. Gaussian interval calls also replay nine generated bit pins from
`tests/data/plain_api.txt`; version text is compared with the C library. The import check rejects external MinGW runtime DLLs.
The wine prefix is isolated under `target/xll/wine`. The DLL overrides disable
Mono and HTML setup; no Excel installation is needed for the harness:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-phys-stats-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_physstats.xll target/xll/fixture_results.tsv tests/fixtures
```

Run from the checkout root so the document path `docs/excel-xll.md` resolves.
`excel-xll/tests/docs.h` is included in the harness. It requires every registered
Excel id exactly once in the function table, calls exported UDFs for the example,
and compares the output block line by line. It reports the first differing line
with expected and actual text. Self-tests cover changed lines, missing markers,
wrong fences, truncated blocks and extra output. Each new check runs under one
minute. The harness does not replace the owner's installation check in real Excel.

### Example checks

The harness prints three scalar results from different modules and one deliberate
`#NUM!` case. Numbers use 12 significant digits (`%.12g`); the formula before ` = `
can be entered directly in Excel. Other harness diagnostics appear separately.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-phys-stats/blob/main/LICENSE-APACHE), at your option.
