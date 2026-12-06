# MATLAB and Octave interface

## Status

The `ricemath.physstats` namespace is not published. It exposes all 30 numerical functions in double and single precision through one MEX gateway linked to the
C library. No File Exchange upload or downloadable package is provided. The package builder produces a local Octave binary package for the Octave ABI and
platform used to compile the gateway. Keep the wrappers and C library from the same checkout. See [the C API](c-api.md) for domains, status codes and ownership.

## Build with Octave

Use Octave 8 or later, `mkoctfile`, a C compiler, Python 3 (for the export list), the `tar` command, and the Rust toolchain with locked dependencies available
offline. From the checkout root, these are the Linux build commands used by the gate:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-phys-stats-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex \
  -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
  target/release/libricemath_phys_stats_capi.a -ldl -lpthread -lm \
  -o target/matlab/ricemath_physstats_mex.mex
```

For checkout use, run these commands in Octave from the checkout root. Absolute paths keep the namespace available when an example changes directory:

```octave
root = pwd();
addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'));
ricemath.physstats.version()
run(fullfile(root, 'matlab', 'examples', 'example.m'));
```

To build and install a package, use a destination outside the checkout:

```octave
addpath(fullfile(root, 'matlab', 'pkg'));
out_dir = tempname();
archive = build_pkg(out_dir, fullfile(root, 'target', 'matlab', ...
                                    'ricemath_physstats_mex.mex'));
pkg('install', '-local', archive);
rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
       fullfile(root, 'target', 'matlab'));
clear ricemath_physstats_mex ricemath_physstats_call;
pkg('load', 'ricemath-physstats');
ricemath.physstats.normal_sf(3)
```

`build_pkg(out_dir, mex_file)` returns the absolute path of `ricemath-physstats-0.1.0.tar.gz`. It stages `matlab/src`, the generated `+ricemath` namespace, the
supplied MEX, `DESCRIPTION`, a generated `INDEX`, and both licence files under `out_dir`; it removes the temporary staging folder on return. It rejects output
directories inside the checkout. The `INDEX` uses `tools/matlab/gen_mex.py --list`, plus `ricemath.physstats.version`. The package includes a `COPYING` file as
required by Octave. The Rust static library is linked into the supplied MEX; a separate shared C library is not needed at load time. The source copy is included
for reference; installation uses the prebuilt MEX and does not rebuild it.

`pkg load` is required in each new Octave session. To remove the local install, use `pkg('unload', 'ricemath-physstats')` then `pkg('uninstall', '-local',
'ricemath-physstats')`. The package test uses temporary installation prefixes and registry files in a child Octave process, then uninstalls and removes its
temporary folders.

## Build with MATLAB

Build the Rust static C library as above. With a configured C compiler, this Linux MATLAB command builds the gateway using the classic separate-complex API:

```octave
mex('-R2017b', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_phys_stats_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_physstats_mex');
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'));
```

The `-R2017b` option selects the separate-complex API used by this gateway. Other platforms need their native static library filename and linker options.
Compile a fresh MEX for MATLAB; the Octave binary is not a MATLAB binary. MATLAB does not use Octave's `pkg` installer.

The gate does not run MATLAB: no MATLAB licence is available. MATLAB compilation, execution and `checkcode` are owner validation steps (D54). Run `checkcode` on
the wrapper functions, shared call helper and example before distribution.

## API

Use the full namespace `ricemath.physstats.<function>(arguments)`. Inputs are full, real numeric arrays; singleton dimensions broadcast. Floating inputs are
converted to double unless **any** input is `single`, including a count input; then the C `_f32` export is selected and floating results are `single`. Mixed
inputs therefore select single precision. There are no MATLAB `_f32` function names. Count inputs must be integers representable as `uint32`; the core applies
its stricter maximum of 1,000,000. Count results are `uint32` in either precision. Multi-value results are scalar structs whose named fields are arrays with the
broadcast shape. A one-value result is the array itself.

Counts and means are event numbers; `p`, `cl`, `CLs`, `q`, exposure ratios and trial factors are dimensionless. `z` and `n_sigma` are Gaussian standard
deviations. `sigma` sets the units of `expected_cls_limit`. The table lists each C export pair and the arguments in their required order. Result fields follow
the C output order; `value` denotes an array rather than a struct field.

| C exports (double / single) | MATLAB call | Arguments | Result / fields |
|---|---|---|---|
| `rm_physstats_asimov_discovery_z` / `rm_physstats_asimov_discovery_z_f32` | `ricemath.physstats.asimov_discovery_z(s, b)` | `s, b` | value |
| `rm_physstats_asimov_discovery_z_unc` / `rm_physstats_asimov_discovery_z_unc_f32` | `ricemath.physstats.asimov_discovery_z_unc(s, b, sigma_b)` | `s, b, sigma_b` | value |
| `rm_physstats_asimov_exclusion_z` / `rm_physstats_asimov_exclusion_z_f32` | `ricemath.physstats.asimov_exclusion_z(s, b)` | `s, b` | value |
| `rm_physstats_normal_sf` / `rm_physstats_normal_sf_f32` | `ricemath.physstats.normal_sf(z)` | `z` | value |
| `rm_physstats_normal_cdf` / `rm_physstats_normal_cdf_f32` | `ricemath.physstats.normal_cdf(z)` | `z` | value |
| `rm_physstats_z_from_p` / `rm_physstats_z_from_p_f32` | `ricemath.physstats.z_from_p(p)` | `p` | value |
| `rm_physstats_p_value_from_q` / `rm_physstats_p_value_from_q_f32` | `ricemath.physstats.p_value_from_q(q)` | `q` | `p`, `z` |
| `rm_physstats_p_value_q_tilde` / `rm_physstats_p_value_q_tilde_f32` | `ricemath.physstats.p_value_q_tilde(q, mu_over_sigma)` | `q, mu_over_sigma` | `p`, `z` |
| `rm_physstats_cls_from_q` / `rm_physstats_cls_from_q_f32` | `ricemath.physstats.cls_from_q(q, q_asimov)` | `q, q_asimov` | value |
| `rm_physstats_expected_cls_limit` / `rm_physstats_expected_cls_limit_f32` | `ricemath.physstats.expected_cls_limit(sigma, cl, n_sigma)` | `sigma, cl, n_sigma` | value |
| `rm_physstats_gross_vitells_p_global` / `rm_physstats_gross_vitells_p_global_f32` | `ricemath.physstats.gross_vitells_p_global(q, n_ref, q_ref)` | `q, n_ref, q_ref` | value |
| `rm_physstats_trials_factor` / `rm_physstats_trials_factor_f32` | `ricemath.physstats.trials_factor(q, n_ref, q_ref)` | `q, n_ref, q_ref` | value |
| `rm_physstats_sidak_p_global` / `rm_physstats_sidak_p_global_f32` | `ricemath.physstats.sidak_p_global(p_local, trials)` | `p_local, trials` | value |
| `rm_physstats_li_ma_z` / `rm_physstats_li_ma_z_f32` | `ricemath.physstats.li_ma_z(n_on, n_off, alpha)` | `n_on, n_off, alpha` | value |
| `rm_physstats_onoff_profile_b` / `rm_physstats_onoff_profile_b_f32` | `ricemath.physstats.onoff_profile_b(n_on, n_off, tau, s)` | `n_on, n_off, tau, s` | value |
| `rm_physstats_onoff_q` / `rm_physstats_onoff_q_f32` | `ricemath.physstats.onoff_q(n_on, n_off, tau, s)` | `n_on, n_off, tau, s` | value |
| `rm_physstats_poisson_pmf` / `rm_physstats_poisson_pmf_f32` | `ricemath.physstats.poisson_pmf(n, mu)` | `n, mu` | value |
| `rm_physstats_poisson_cdf` / `rm_physstats_poisson_cdf_f32` | `ricemath.physstats.poisson_cdf(n, mu)` | `n, mu` | value |
| `rm_physstats_poisson_sf` / `rm_physstats_poisson_sf_f32` | `ricemath.physstats.poisson_sf(n, mu)` | `n, mu` | value |
| `rm_physstats_cls_values` / `rm_physstats_cls_values_f32` | `ricemath.physstats.cls_values(n, s, b)` | `n, s, b` | `cl_sb`, `cl_b`, `cls` |
| `rm_physstats_cls_upper_limit` / `rm_physstats_cls_upper_limit_f32` | `ricemath.physstats.cls_upper_limit(n, b, cl)` | `n, b, cl` | value |
| `rm_physstats_cls_expected_limits` / `rm_physstats_cls_expected_limits_f32` | `ricemath.physstats.cls_expected_limits(b, cl)` | `b, cl` | `minus_2`, `minus_1`, `median`, `plus_1`, `plus_2` |
| `rm_physstats_discovery_p_value` / `rm_physstats_discovery_p_value_f32` | `ricemath.physstats.discovery_p_value(n, b)` | `n, b` | `p`, `z` |
| `rm_physstats_lr_discovery_z` / `rm_physstats_lr_discovery_z_f32` | `ricemath.physstats.lr_discovery_z(n, b)` | `n, b` | value |
| `rm_physstats_discovery_count` / `rm_physstats_discovery_count_f32` | `ricemath.physstats.discovery_count(b, z)` | `b, z` | `uint32` value |
| `rm_physstats_fc_acceptance` / `rm_physstats_fc_acceptance_f32` | `ricemath.physstats.fc_acceptance(mu, b, cl)` | `mu, b, cl` | `n_low`, `n_high` (`uint32`) |
| `rm_physstats_fc_interval` / `rm_physstats_fc_interval_f32` | `ricemath.physstats.fc_interval(n, b, cl, step, mu_max)` | `n, b, cl, step, mu_max` | `lower`, `upper` |
| `rm_physstats_upper_limit` / `rm_physstats_upper_limit_f32` | `ricemath.physstats.upper_limit(n, cl)` | `n, cl` | value |
| `rm_physstats_lower_limit` / `rm_physstats_lower_limit_f32` | `ricemath.physstats.lower_limit(n, cl)` | `n, cl` | value |
| `rm_physstats_central_interval` / `rm_physstats_central_interval_f32` | `ricemath.physstats.central_interval(n, cl)` | `n, cl` | `lower`, `upper` |
| `rm_physstats_version` | `ricemath.physstats.version()` | none | version character vector |

`minus_2`, `minus_1`, `median`, `plus_1`, `plus_2` are expected CLs upper limits at the five normal bands. `lower`/`upper` are interval endpoints;
`n_low`/`n_high` are inclusive acceptance counts. `cl_sb`, `cl_b` and `cls` are CLs+b, CLb and their ratio. `p` and `z` are the p-value and significance. The C
utility exports `rm_physstats_error_kind` and `rm_physstats_error_kind_name` are used internally for errors; they have no separate public MATLAB functions.

For every numerical function, `result = ricemath.physstats.normal_sf(3)` throws on a native error. `[result, err] = ricemath.physstats.normal_sf(3)` instead
returns `err = []` on success, or `result = []` and an error struct on failure. If any array element fails, the entire call fails and no partial result escapes.
Wrapper shape and type errors still throw in the two-output form. `version()` has only one output.

The identifiers are `ricemath:physstats:invalid_input`, `ricemath:physstats:no_value`, `ricemath:physstats:null_pointer`, `ricemath:physstats:panic` and
`ricemath:physstats:unknown`, matching the C kind names. The gateway supplies its own pointers; a null pointer fault would indicate a boundary fault. Unknown
function names and wrong shapes/types are `invalid_input`. The builder uses `ricemath:physstats:package` for a missing MEX or a checkout output directory.

| Error field | Meaning |
|---|---|
| `status` | Full C status: kind plus 256 times the one-based argument position |
| `kind_name` | C kind name, such as `invalid_input` or `no_value` |
| `message` | Full text used by the throwing form |
| `code` | Code copied from the C detail struct |
| `set` | `uint32` mask selecting optional numeric fields |
| `field`, `reason` | Core argument name (possibly empty) and explanation |
| `expected`, `found`, `index` | Optional `uint64` fields, present only when selected by `set` |
| `expected_value`, `found_value` | Optional double fields, present only when selected by `set` |

Current core errors carry text only. Details belong to each call and are not stored in global state. See [the C guide](c-api.md) for the complete mask and
status conventions and [the specs](../spec/) for mathematical input domains.

## Bits

The gateway performs no statistical calculations. Results retain the Rust core's f64 or f32 bits, including signed zero. All transcendental operations run
through the core's `libm`. Compare `num2hex` or `typecast` representations when verifying bits; decimal printouts are rounded. `uint32` count results retain
their integer values. Input conversion to the selected precision still rounds as usual.

## Lint and tests

Run `nice -n 10 tools/gate.sh` from the checkout root. A passing run ends in `GATE GREEN`. The MATLAB steps check generated files with `python3 -I
tools/matlab/gen_mex.py --check`, then run `mh_style matlab/`, `mh_lint matlab/` and `mh_metric --ci matlab/` (MISS_HIT). C gateway checks use gcc warnings and
analysis, clang-tidy and cppcheck when available. The gate builds the MEX with `mkoctfile --mex`, emits the native Rust fixture results, and runs every
`matlab/tests/test_*.m` through `matlab/tests/run_tests.m`.

To repeat that test step after compiling:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet \
  -p ricemath-phys-stats-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_PHYS_STATS_RESULTS="$PWD/target/matlab/fixture_results.tsv" \
  octave --no-gui --no-window-system --norc --quiet --eval \
  "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

The replay covers every fixture record in both precisions, checking result bits, status, field names and error details against native Rust results.
`test_docs.m` compares the example source and output with this document and reports the first changed output line; it also checks every `--list` name.
`test_pkg.m` builds and installs the tarball, removes checkout binding access by using a fresh process, loads the package, calls double and single functions,
then uninstalls it. New tests finish within one minute.

Any necessary MATLAB lint exception uses only `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`; no unexplained
suppression is accepted.

## Example

The checked [example script](../matlab/examples/example.m) makes five calls across the normal, Asimov, Poisson, counting and look-elsewhere modules, then
returns a deliberate zero-background error in the two-output form. All floating printouts use `%.12g`.

```matlab
% Typical counting-experiment calls and a returned error.
% Copyright (c) 2026 Kevin J. Rice
fprintf('normal_sf(3) = %.12g\n', ricemath.physstats.normal_sf(3));
fprintf('asimov_discovery_z(10, 100) = %.12g\n', ...
        ricemath.physstats.asimov_discovery_z(10, 100));
fprintf('poisson_pmf(10, 3.2) = %.12g\n', ricemath.physstats.poisson_pmf(10, 3.2));
observed = ricemath.physstats.discovery_p_value(10, 3.2);
fprintf('discovery_p_value(10, 3.2) = [%.12g, %.12g]\n', observed.p, observed.z);
fprintf('sidak_p_global(single(0.01), 5) = %.12g\n', ...
        ricemath.physstats.sidak_p_global(single(0.01), 5));
[value, fault] = ricemath.physstats.asimov_discovery_z(10, 0);
fprintf('error: status=%.12g kind=%s field=%s reason=%s\n', ...
        fault.status, fault.kind_name, fault.field, fault.reason);
```

<!-- expected output of matlab/examples/example.m -->
```text
normal_sf(3) = 0.00134989803163
asimov_discovery_z(10, 100) = 0.983991644757
poisson_pmf(10, 3.2) = 0.00126472006344
discovery_p_value(10, 3.2) = [0.00176188786818, 2.91791749451]
sidak_p_global(single(0.01), 5) = 0.0490099489689
error: status=513 kind=invalid_input field=b reason=must be above 0
```
