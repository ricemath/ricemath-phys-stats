# Release notes

This file lists what is new for a user in each release. The newest release is first.

## Unreleased

- Gate (review only): when `SKYBUILD_REVIEW_BASE` names the base commit, `tools/gate.sh` runs only the steps of the languages that the change touches (`tools/gate_scope.py`); a failing short step makes the whole gate run. The merge gate runs every step as before.
<!-- parts -->
- Batch (feature `simd`): the AVX2 kernels of `onoff_profile_b_batch` are rewritten as one kernel for `f32` and one for `f64`. They are now faster than the scalar loop (the `f64` kernel was slower before). Result bits do not change. `docs/benchmarks.md` has the new times and the cause.
- Docs and gate: pages for Kotlin, PHP, Swift and Visual Basic (packages in preparation); the Languages line links to them, and the gate runs each `gate.sh` of these folders when it exists.
- C library: the shared library now names itself by its file name (SONAME on Linux, install name `@rpath/...` on macOS), so a program linked with it starts on another computer and no longer looks for the build folder.
- Gate and C tests: the macro `OVERFLOW` of `capi/tests/smoke.c` is now `SMOKE_OVERFLOW`, so the smoke program builds on macOS, whose `math.h` defines `OVERFLOW`. The gate also builds the smoke program with `-DOVERFLOW=3 -DUNDERFLOW=4 -DDOMAIN=1`, so such a clash is found on Linux too. No check changed.
- Gate and CI: the tests of the core crate now run on the unpacked crate package, as a user gets it, with no python3, node or git. Tests of the repository itself (documents, other language folders, tools) are left out of the package by `include` in `Cargo.toml` and still run in `tools/gate.sh`.
- Gate: the Ada step puts `$HOME/.local/opt/gnatcheck/gate-bin` first on the PATH when the folder exists, so gnatcheck runs there and is skipped only where it is not installed. `ada/gnatcheck.rules` now has the four valid rules. A missing AUnit is an error when gprbuild is found.
- Rust API (for release 0.2.0): `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` of `uncertain` are now the shared types of `ricemath-core` (alias `num_core`), so a measured value can go into any ricemath library with no conversion. They stay at the same paths; `uncertain::Fraction` is also exported, so `Measured::from_fraction` works. `Measured::new` now returns the shared `num_core::measured::UncertainError`; `From` turns it into the `UncertainError` of this library with the same text. Values, warnings and error texts do not change. The `Float` trait has `MeasuredFloat` as a supertrait.
- Gate: the GitHub workflow `gate` runs on push only for `main`, `dev-*` and `release/**` branches and for tags, and on pull requests; a newer push cancels the older run of the same branch, except for tags and release branches. Task branches are checked on the computer before the merge.
- Fortran, MATLAB, COBOL, Perl and Excel XLL: `count_ratio_interval` and `hardness_ratio_interval` give limits for the ratio of two counts and for the hardness ratio. A limit that does not exist is NaN with a status or kind (Fortran, MATLAB, COBOL), `undef` with the kind `absent_limit` (Perl) or the cell error `#N/A` (XLL). The hardness upper limit is 1 when the rate ratio has none.
- Python, R, Java and C#: `count_ratio_interval` and `hardness_ratio_interval` (C#: `CountRatioInterval`, `HardnessRatioInterval`; Java: `RatioLimits.count`, `RatioLimits.hardness`) give limits for the ratio of two counts and for the hardness ratio, with the methods exact, wilson and bayes. An upper limit that does not exist is `None` (Python), `NA_real_` (R), an empty `OptionalDouble` (Java) or `null` (C#), each with the kind `absent_limit`, never a number. Tests replay the oracle rows of the Rust functions.
- Docs: the WebAssembly page no longer says that the C library lacks the ten functions `beta_cdf` to `wstat`; the gate's page check now fails on a page that says the C library lacks a function the C header declares.
- MATLAB and Octave: `cash`, `cstat`, `cstat_expected` and `wstat` take vectors of counts and reals (double precision). A bad call names the bad input. A coverage test fails when a function of the C header has no MATLAB file.
- WebAssembly and JavaScript: `countRatioInterval` and `hardnessRatioInterval` give limits for the ratio of two counts and for the hardness ratio, with the methods `'exact'`, `'wilson'` and `{ kind: 'bayes', priorA, priorB }`. An upper limit that does not exist is `null`, not a number. Excel add-in: `PHYSSTATS.COUNT_RATIO_INTERVAL` and `PHYSSTATS.HARDNESS_RATIO_INTERVAL`; an upper limit that does not exist is the cell error `#N/A`. Tests replay the oracle rows of the Rust functions.
- Gate: when the Ada gnatcheck step fails, it prints each finding (file, line, column and rule text) from `target/ada/gnatcheck.out`, deletes that report before each run, and prints the gnatcheck output and the report path when no finding is there.
- Ada: `Count_Ratio.Count_Ratio_Interval` and `Count_Ratio.Hardness_Ratio_Interval` give limits for the ratio of two counts and for the hardness ratio, with the methods `Exact`, `Wilson` and `Bayes`. An upper limit that does not exist gives a result with `Has_High` False and no `High`, not a number. A test replays the oracle rows of the Rust function.
- Go: `CountRatioInterval` and `HardnessRatioInterval` give limits for the ratio of two counts and for the hardness ratio, with the methods `RatioExact`, `RatioWilson` and `RatioBayes`. An upper limit that does not exist gives `hasHigh` false, not a number. A test replays the oracle rows of the Rust library.
- Rust: `count_ratio_interval` and `hardness_ratio_interval` give limits for the ratio of two counts and for the hardness ratio, with the methods Exact, Wilson and Bayes. An upper limit that does not exist (`b = 0`) is absent. The background is not subtracted.
- C: `rm_physstats_count_ratio_interval` and `rm_physstats_hardness_ratio_interval` (each with `_f32`). An upper limit that does not exist gives NaN and the new status `RM_PHYSSTATS_ABSENT_LIMIT` (6), never 0.
- Tests: `cargo test --workspace` passes on a computer that has only Rust. A test that needs another program prints a SKIP line when the program is missing; the gate (`RICEMATH_REPO_TESTS=1`) fails instead.
- Excel XLL: `ONOFF_P_BI` and `ONOFF_Z_BI` (the binomial on/off p-value and significance) are now in the add-in, with the same error rules as the other functions.
- R: the same 10 functions, each with `single = TRUE` for 32-bit numbers.
- C, C#, Java and Python: the 10 functions for fractions, the beta function, and the Cash and W statistics (`beta_cdf`, `beta_quantile`, `fraction_interval_bayes`, `fraction_median_bayes`, `fraction_interval_exact`, `fraction_interval_wilson`, `cash`, `cstat`, `cstat_expected`, `wstat`), each with a `float` form. Arrays go in as a pointer and a length. The Python functions are in the ctypes package; the compiled module does not have them yet.
- COBOL: a coverage test in the gate fails when a function with an uncertainty form has no `-U` entry in `cobol/`, and a new page `docs/cobol.md` shows a plain call and a call with an uncertainty for each function.
- Python: a source package that builds without a prebuilt C library, and a `free-threaded` build for Python 3.14t (not on PyPI yet).
- WebAssembly and JavaScript: the six scalar fraction and beta functions and the four Cash functions (`cash`, `cstat`, `cstat_expected`, `wstat`) are available. Excel add-in: the ten fraction, beta and Cash functions are available. Perl: the same ten functions. Ada: `cls_values`. A test in `tests/` fails when a function of the C header is missing in `ada/`, `wasm/`, `excel/` or `perl/`. Present functions are unchanged.
- Ada: uncertainty forms `P_Value_Q_Tilde`, `Gross_Vitells_P_Global`, `Trials_Factor`, `Expected_Cls_Limit`, `Central_Interval` and `Asimov_Discovery_Z_Unc` in `Uncertain`; the three-input forms use `Measured_Result_3`. The gate now fails when a function with a C uncertainty form has no Ada form and is not in the reasoned list of `tests/ada_uncertain_coverage.rs`.  Plain calls are unchanged.
- Ada: uncertainty form `Fc_Interval` in `Uncertain`, with four `Measured` inputs and two outputs in `Pair_Result_4`. `Cls_Values`, `Cls_Upper_Limit` and `Cls_Expected_Limits` have no plain Ada function, so they are in the reasoned list of the coverage test.
- Ada: uncertainty forms `P_Value_From_Q` and `Discovery_P_Value` in `Uncertain`, with two outputs (p and z) in `Pair_Result`. Plain calls are unchanged.
- Ada: 10 new functions in the packages `Beta`, `Fraction` and `Cash`: `Beta_Cdf`, `Beta_Quantile`, `Fraction_Interval_Bayes`, `Fraction_Median_Bayes`, `Fraction_Interval_Exact`, `Fraction_Interval_Wilson`, `Cash`, `Cstat`, `Cstat_Expected` and `Wstat`. Present functions are unchanged.
- Go: 10 new functions: `BetaCdf`, `BetaQuantile`, `FractionIntervalBayes`, `FractionMedianBayes`, `FractionIntervalExact`, `FractionIntervalWilson`, `Cash`, `Cstat`, `CstatExpected` and `Wstat`. Present functions are unchanged.
- Rust: 5 new functions: `onoff_p_bi` and `onoff_z_bi` (the binomial significance of an on/off count), and `fc_gauss_acceptance`, `fc_gauss_interval` and `fc_gauss_interval_sigma` (the Feldman-Cousins interval of a Gaussian mean that cannot be negative). No result of a present function changes.
- C and the languages over it (C#, Java, Python, Perl, MATLAB and Octave, R, Fortran, COBOL): the five functions `onoff_p_bi`, `onoff_z_bi`, `fc_gauss_acceptance`, `fc_gauss_interval` and `fc_gauss_interval_sigma`, in double and single precision.
- Go and Ada: the five functions `onoff_p_bi`, `onoff_z_bi`, `fc_gauss_acceptance`, `fc_gauss_interval` and `fc_gauss_interval_sigma` (Go: `OnoffPBi` and others; Ada: package `Z_Bi_Fc_Gauss`). Then WebAssembly, JavaScript (`onoffPBi`, `onoffZBi`, `fcGaussAcceptance`, `fcGaussInterval`, `fcGaussIntervalSigma`) and the Excel add-in (`PHYSSTATS.ONOFF_P_BI` and four more); the Excel XLL does not have them yet.
- C: the release has archives for Windows on ARM64 and, for x86_64 Linux and Windows, archives for the processor levels x86-64-v3 and x86-64-v4. The normal archives stay as they are and are recommended.
- C#: 28 new overloads with the same name that take `Measured` (value and standard deviation) for each real input and give an `UncertainResult` with the gradient and the warnings, and 28 `Propagate` methods that take spans and a correlation matrix. Plain calls do not change.
- Documentation: a new guide page, "Numbers with an uncertainty", shows the plain call and the uncertain call side by side, and explains `std_dev`, warnings, unavailable outputs, correlated inputs and the first-order method. `docs/pages/functions.md` names the uncertain form of each function. The README has a later section on it. Plain calls do not change.
- Rust: 10 new functions: `beta_cdf`, `beta_quantile`, `fraction_interval_bayes`, `fraction_median_bayes`, `fraction_interval_exact`, `fraction_interval_wilson`, `cash`, `cstat`, `cstat_expected` and `wstat`. Present functions are unchanged.
- Rust: the gate checks that an exact number of the new functions is a fraction of two integers, never rounded decimal text. No result changes.

- Excel: 28 new functions with `_U` at the end (for example `PHYSSTATS.ASIMOV_DISCOVERY_Z_U`) in the Office add-in and in the XLL. The arguments are the inputs, then one standard deviation for each input; the result is a row of value, std_dev and note for each output. Existing formulas do not change.

- MATLAB and Octave: the functions with a C `_propagate` entry accept scalar structs `struct('value', ..., 'std_dev', ...)` mixed with plain numbers and return `value`, `std_dev`, `gradient` and `unavailable`. A warning with identifier `ricemath:physstats:near_limit` names an input near its limit. Plain calls do not change. See [the guide](docs/matlab.md#measured-inputs).

- Java: a compatibility test runs plain `double` and `float` calls of every method with a `Measured` overload without casts and checks the result bits, signatures and error messages. The Java README shows plain and measured calls side by side; plain calls do not change.

- Perl: the functions with a C `_propagate` entry accept `{ value => ..., std_dev => ... }` records mixed with plain numbers and return `value`, `std_dev` and `gradient`. `carp` emits `near_limit`; lost outputs are `undef` with a reason in `unavailable`. Plain calls do not change.

- Python: the functions with a C `_propagate` entry accept uncertain scalars (objects with `nominal` and `std_dev`) mixed with plain numbers, emit `NearLimitWarning`, and return `None` fields with a reason in `unavailable` for outputs lost at a jump. The ctypes layer only; the pyo3 module is unchanged.

- C#: the NuGet package `RiceMath.PhysStats` holds the C library for linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64, so `dotnet add package RiceMath.PhysStats` needs no C library. The package is not published yet; the workflow `nuget.yml` builds it and publishes on a `v*` tag.

- Plain Rust and C signatures and scalar result bits have a generated compatibility baseline.
  [Uncertainty scope](docs/uncertainty-scope.md) lists real-input limits and formula seams;
  [scalar benchmarks](docs/benchmarks.md#plain-scalar-calls) record plain-call timings.

- New cargo feature `simd` (off by default): AVX2 kernels for `onoff_profile_b_batch`, chosen at run time. Results have the same bits as the scalar kernel. `batch_kernel()` returns "avx2" or "scalar". `batch::force_scalar_kernel` forces the scalar kernel in tests.

- With feature `simd` on ARM64, NEON kernels run `onoff_profile_b_batch`, and `batch_kernel()` returns "neon". Results have the same bits as the scalar kernel.

- Rust: `onoff_profile_b_batch` writes scalar results for input slices. Length errors leave outputs unchanged. `batch_kernel` returns `"scalar"`.

- Go: install with `go get ricemath.com/phys-stats@v0.1.2`. You can also build it from a checkout, as [docs/go.md](docs/go.md) shows.
- C library: the optional header `ricemath_phys_stats_uncertain.h` adds measured (`_u`) and propagation (`_propagate`) calls, each with an `_f32` twin, for the 21 functions with one real output. [docs/c-api.md](docs/c-api.md) describes them.
- C library: 60 numerical entry points and three utilities. They are in this repository, in no package registry. [docs/c-api.md](docs/c-api.md) shows how to build them.
- Perl: install with `cpanm Math::RiceMath::PhysStats`; the distribution is on CPAN. MATLAB and Octave, and Excel: guides are in this repository, in no package registry. Build from a checkout.
## Rust 0.1.2 and Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example. See also [docs/pages/functions.md](docs/pages/functions.md).
- No change to the functions or their results.
- JavaScript and TypeScript (npm) 0.1.2: 2026-12-17
- Go 0.1.2: 2026-12-17
- Perl (CPAN) 0.1.2: 2026-12-17
- C library archives 0.1.2: 2026-12-17

## Python 0.1.1 (2026-12-11)

- First release of the Python package `pyrmathphysstats` on PyPI.
- It calls the same 30 functions as the Rust crate, with f64 and f32 values.
- See the [Python guide](docs/python.md).

## JavaScript 0.1.1 (2026-12-10)

- First release of the npm package `@ricemath/phys-stats`.
- It gives the same 30 functions as a WebAssembly module, with f64 and f32 calls.
- See the [JavaScript guide](docs/wasm.md).

## Rust 0.1.1 (2026-12-08)

- A README for users of the crate on crates.io.
- No change to the 30 functions.

## Rust 0.1.0 (2026-12-08)

First release of the Rust crate `ricemath-phys-stats` on crates.io.

- Gaussian tails and significance: `normal_sf`, `normal_cdf`, `z_from_p`.
- Stable Poisson probabilities: `poisson_pmf`, `poisson_cdf`, `poisson_sf`.
- Classical Poisson limits: `upper_limit`, `lower_limit`, `central_interval` (Garwood).
- Asimov significance: `asimov_discovery_z`, `asimov_discovery_z_unc`, `asimov_exclusion_z`.
- Observed count significance: `discovery_p_value`, `lr_discovery_z`, `discovery_count`.
- CLs method and expected bands: `cls_values`, `cls_upper_limit`, `cls_expected_limits`.
- Feldman-Cousins Poisson intervals: `fc_acceptance`, `fc_interval`.
- Asymptotic profile likelihood: `p_value_from_q`, `p_value_q_tilde`, `cls_from_q`, `expected_cls_limit`.
- On/off profile likelihood: `li_ma_z`, `onoff_profile_b`, `onoff_q`.
- Look-elsewhere corrections: `gross_vitells_p_global`, `trials_factor`, `sidak_p_global`.
- All 30 functions work with f32 and f64, allocate no memory, and work without the standard library.
- Bad input gives an `Error` and not a wrong number.
