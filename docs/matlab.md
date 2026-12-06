# MATLAB and Octave interface

## Status

`ricemath.physstats` is not published. Its 30 numerical functions support double and single precision through one MEX gateway linked to the C library.
Build a local Octave binary package for the compiling Octave ABI and platform. Keep wrappers and library from the same checkout; see [the C API](c-api.md).

## Build with Octave

Use Octave 8+, `mkoctfile`, a C compiler, Python 3, `tar`, and Rust with locked dependencies available offline. From the checkout root, the gate builds with:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-phys-stats-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex \
  -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
  target/release/libricemath_phys_stats_capi.a -ldl -lpthread -lm \
  -o target/matlab/ricemath_physstats_mex.mex
```

For checkout use, run in Octave from the checkout root:

```octave
root = pwd();
addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'));
run(fullfile(root, 'matlab', 'examples', 'example.m'));
```

Build outside the checkout, then install and switch to the installed bindings:

```octave
addpath(fullfile(root, 'matlab', 'pkg'));
archive = build_pkg(tempname(), fullfile(root, 'target', 'matlab', ...
                                      'ricemath_physstats_mex.mex'));
pkg('install', '-local', archive);
rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
       fullfile(root, 'target', 'matlab'));
clear ricemath_physstats_mex ricemath_physstats_call;
pkg('load', 'ricemath-physstats');
ricemath.physstats.normal_sf(3)
```

`build_pkg(out_dir, mex_file)` returns `ricemath-physstats-0.1.0.tar.gz` as an absolute path. It rejects checkout destinations and removes its temporary staging folder.
The archive contains `matlab/src`, generated `+ricemath`, the prebuilt MEX, `DESCRIPTION`, both licences, `COPYING`, and `INDEX` from `gen_mex.py --list` plus `version`.
Installation uses the prebuilt MEX with its statically linked library. Run `pkg load` each session; remove with `pkg('unload', 'ricemath-physstats')`, then `pkg('uninstall', '-local', 'ricemath-physstats')`.

## Build with MATLAB

Build the Rust static library above. With a configured C compiler, use this Linux command; other platforms need native library filenames and linker options:

```octave
mex('-R2017b', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_phys_stats_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_physstats_mex');
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'));
```

`-R2017b` selects the gateway's separate-complex API. Compile a fresh MATLAB MEX; MATLAB does not use Octave's binary or `pkg` installer.
The gate has no MATLAB licence. MATLAB compilation, execution and `checkcode` on wrappers, the shared helper and example are owner steps (D54).

## API

Use full namespace calls. Inputs are full, real numeric arrays with singleton broadcasting. Any `single` input (including counts) selects C `_f32` and single floating results; otherwise floating inputs/results are double.
Counts must fit `uint32`; the core maximum is 1,000,000. Count results remain `uint32`. One-value results are arrays; multiple values form scalar structs with broadcast-shaped fields.
Counts and means are event numbers; probabilities, confidence levels, likelihood ratios and exposure/trial factors are dimensionless. Significances are Gaussian standard deviations; `sigma` sets expected-limit units.
The table gives argument and result order; “value” denotes the result array. Expected-limit fields are the five normal bands; interval endpoints and acceptance counts are inclusive as specified in [the specs](../spec/).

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

For numerical functions, `result = ricemath.physstats.normal_sf(3)` throws on native errors. `[result, err] = ricemath.physstats.normal_sf(3)` returns `err = []` on success, or `result = []` and an error struct on failure.
An element failure rejects the whole array. Wrapper shape/type errors still throw with two outputs. `version()` has one output; C error-kind utilities have no separate public MATLAB functions.
Identifiers use prefix `ricemath:physstats:` with `invalid_input`, `no_value`, `null_pointer`, `panic`, or `unknown`. Wrong names/shapes/types are `invalid_input`; builder path faults use `package`.
Error fields: `status` (kind plus 256 times argument position), `kind_name`, `message`, `code`, `set` (`uint32` mask), `field` and `reason`.
Optional `expected`, `found`, `index` are `uint64`; `expected_value`, `found_value` are double, present only when selected by `set`. Current core errors carry text only; details belong to the call. See [C status conventions](c-api.md).

## Bits

The gateway preserves core f64/f32 bits, including signed zero, and `uint32` counts. Transcendentals use core `libm`; input conversions still round. Compare `num2hex` or `typecast`, since decimal output rounds.

## Lint and tests

Run `nice -n 10 tools/gate.sh`; success ends with `GATE GREEN`. It checks `python3 -I tools/matlab/gen_mex.py --check`, MISS_HIT (`mh_style matlab/`, `mh_lint matlab/`, `mh_metric --ci matlab/`), and gateway gcc, clang-tidy and cppcheck checks when available.
`run_tests.m` runs every `test_*.m`: fixture replay checks native Rust bits, statuses and error details in both precisions; `test_docs.m` checks source, output (reporting changed lines) and API names.
`test_pkg.m` builds, installs and loads in a child process with temporary prefixes/registries, checks double and single calls, then uninstalls and removes temporary folders. New tests finish within one minute.
Lint exceptions require `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

## Example

The [script](../matlab/examples/example.m) calls five modules and returns a deliberate zero-background error. Floating output uses `%.12g`.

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
