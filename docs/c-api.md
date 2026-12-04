# C API

`ricemath-phys-stats-capi` is an unpublished, thin C interface to the Rust
counting-statistics library. It has no formulas of its own: 30 numerical Rust
functions are exposed as 60 C entry points (double and single precision), with
three additional utilities. A successful output has the bits of the corresponding
Rust result for that precision. Mathematical domains and accuracy bounds remain
those of the [Rust function specs](../spec/) and [README](../README.md).

## Build and link

From the checkout root, with a Rust toolchain and a C99 compiler:

```sh
cargo build --release -p ricemath-phys-stats-capi
mkdir -p target/capi
```

The following commands target Linux, as does the C portion of the gate. The build
produces `target/release/libricemath_phys_stats_capi.a` (static) and
`target/release/libricemath_phys_stats_capi.so` (shared). Link the example statically:

```sh
cc -std=c99 -I capi/include capi/examples/example.c \
  target/release/libricemath_phys_stats_capi.a -ldl -lpthread -lm \
  -o target/capi/example-static
target/capi/example-static
```

Or link the shared library, embedding its current absolute directory for the loader:

```sh
cc -std=c99 -I capi/include capi/examples/example.c \
  -L target/release -lricemath_phys_stats_capi \
  -Wl,-rpath,"$PWD/target/release" -o target/capi/example-shared
target/capi/example-shared
```

Keep the header and library from the same build together. Shared library file
extensions and platform link libraries differ on other systems. For deployment,
choose a loader search path appropriate to the installation.

## Header and names

Include `ricemath_physstats.h` from `capi/include/`. It supports C99 and C++11
(with C linkage). The standard-library-only generator reads the binding declarations:

```sh
python3 -I tools/gen_capi.py
python3 -I tools/gen_capi.py --check
```

Do not edit the generated header by hand. Numerical names are
`rm_physstats_` followed by the Rust function name. Unsuffixed functions use
`double` (`f64`); `_f32` twins use `float` (`f32`) for floating inputs and outputs.
Counts use `uint32_t` in both versions. Each numerical call returns an `int32_t`
code; its last two arguments are the output pointer and optional
`RmPhysstatsErrorDetail *detail`.

## Return codes and error details

Zero (`RM_PHYSSTATS_OK`) means success. Otherwise:

```text
code = kind + 256 * parameter_position
kind = rm_physstats_error_kind(code)
```

`parameter_position` is one-based in the C argument list, or zero when the error
has no matching argument. For an associated argument, `code / 256 - 1` gives its
zero-based position; when there is no argument this expression gives -1.
`rm_physstats_error_kind_name` accepts the full code and returns its kind name.

| Kind constant | Value | Name | Meaning |
|---|---:|---|---|
| `RM_PHYSSTATS_OK` | 0 | `ok` | Success |
| `RM_PHYSSTATS_INVALID_INPUT` | 1 | `invalid_input` | Core `Error::InvalidInput` |
| `RM_PHYSSTATS_NO_VALUE` | 2 | `no_value` | Core `Error::NoValue` |
| `RM_PHYSSTATS_NULL_POINTER` | 3 | `null_pointer` | Required output pointer is null |
| `RM_PHYSSTATS_PANIC` | 4 | `panic` | Internal panic caught by the default std build |
| `RM_PHYSSTATS_UNKNOWN_ERROR` | 5 | `unknown_error` | Unrecognized core error |

Unrecognized low-byte kinds have name `unknown`. A null output is checked before
numerical inputs. A non-null invalid pointer cannot be diagnosed by these codes.
Only `detail` may be null. Non-null output and detail pointers must refer to
aligned, writable storage of the declared types and must not overlap.

The caller owns `RmPhysstatsErrorDetail`; no initialization is needed before a
call. On failure the output stays unchanged and the whole detail struct is
written once. On success the output is written first, then every detail field is
zeroed. Check the return code before reading a numerical output.

| Detail field | Type | Meaning |
|---|---|---|
| `code` | `int32_t` | Full return code |
| `set` | `uint32_t` | Mask of populated number fields |
| `expected`, `found`, `index` | `uint64_t` | Integers, if carried by the core error |
| `expected_value`, `found_value` | `double` | Floating numbers, if carried by the core error |
| `field` | `char[32]` | Core field name, or the null output argument name |
| `reason` | `char[128]` | Error explanation |

The mask constants `RM_PHYSSTATS_DETAIL_EXPECTED`, `..._FOUND`, `..._INDEX`,
`..._EXPECTED_VALUE`, and `..._FOUND_VALUE` have values 1, 2, 4, 8, and 16.
Read a number only when its bit is set. The current core errors carry text only,
so these number fields and their mask remain zero. Unset fields and unused text
bytes are zero. Text is zero-terminated UTF-8, truncated at character boundaries
if needed; `field` can be empty when no core field is associated with the error.
Error explanations cross the C boundary through this struct.

## Threads and ownership

The interface has no stored error state and allocates no caller-owned result.
Concurrent calls use separate output and detail storage, or caller synchronization
for shared storage. The kind-name and version pointers refer to immutable static,
zero-terminated strings; do not modify or free them. The three utility functions
take no detail argument. The default std build catches unwinding panics at the
numerical boundary; disabling std removes that catch.

## Function table

The table lists 60 numerical entry points. Arguments below omit the final
`RmPhysstatsErrorDetail *detail`; it is optional for each row. Outputs show the
exact output-pointer declaration. An array output needs a pointer to the whole
array: for `double result[2]`, pass `&result`, as in the example.
Rust names are relative to `ricemath_phys_stats`; each `_f32` row selects `f32`.

| C function | Input arguments | Output pointer | Rust function |
|---|---|---|---|
| `rm_physstats_asimov_discovery_z` | `double s, double b` | `double *out` | `asimov_discovery_z` |
| `rm_physstats_asimov_discovery_z_f32` | `float s, float b` | `float *out` | `asimov_discovery_z` |
| `rm_physstats_asimov_discovery_z_unc` | `double s, double b, double sigma_b` | `double *out` | `asimov_discovery_z_unc` |
| `rm_physstats_asimov_discovery_z_unc_f32` | `float s, float b, float sigma_b` | `float *out` | `asimov_discovery_z_unc` |
| `rm_physstats_asimov_exclusion_z` | `double s, double b` | `double *out` | `asimov_exclusion_z` |
| `rm_physstats_asimov_exclusion_z_f32` | `float s, float b` | `float *out` | `asimov_exclusion_z` |
| `rm_physstats_normal_sf` | `double z` | `double *out` | `normal_sf` |
| `rm_physstats_normal_sf_f32` | `float z` | `float *out` | `normal_sf` |
| `rm_physstats_normal_cdf` | `double z` | `double *out` | `normal_cdf` |
| `rm_physstats_normal_cdf_f32` | `float z` | `float *out` | `normal_cdf` |
| `rm_physstats_z_from_p` | `double p` | `double *out` | `z_from_p` |
| `rm_physstats_z_from_p_f32` | `float p` | `float *out` | `z_from_p` |
| `rm_physstats_p_value_from_q` | `double q` | `double (*out)[2]` | `p_value_from_q` |
| `rm_physstats_p_value_from_q_f32` | `float q` | `float (*out)[2]` | `p_value_from_q` |
| `rm_physstats_p_value_q_tilde` | `double q, double mu_over_sigma` | `double (*out)[2]` | `p_value_q_tilde` |
| `rm_physstats_p_value_q_tilde_f32` | `float q, float mu_over_sigma` | `float (*out)[2]` | `p_value_q_tilde` |
| `rm_physstats_cls_from_q` | `double q, double q_asimov` | `double *out` | `cls_from_q` |
| `rm_physstats_cls_from_q_f32` | `float q, float q_asimov` | `float *out` | `cls_from_q` |
| `rm_physstats_expected_cls_limit` | `double sigma, double cl, double n_sigma` | `double *out` | `expected_cls_limit` |
| `rm_physstats_expected_cls_limit_f32` | `float sigma, float cl, float n_sigma` | `float *out` | `expected_cls_limit` |
| `rm_physstats_gross_vitells_p_global` | `double q, double n_ref, double q_ref` | `double *out` | `gross_vitells_p_global` |
| `rm_physstats_gross_vitells_p_global_f32` | `float q, float n_ref, float q_ref` | `float *out` | `gross_vitells_p_global` |
| `rm_physstats_trials_factor` | `double q, double n_ref, double q_ref` | `double *out` | `trials_factor` |
| `rm_physstats_trials_factor_f32` | `float q, float n_ref, float q_ref` | `float *out` | `trials_factor` |
| `rm_physstats_sidak_p_global` | `double p_local, double trials` | `double *out` | `sidak_p_global` |
| `rm_physstats_sidak_p_global_f32` | `float p_local, float trials` | `float *out` | `sidak_p_global` |
| `rm_physstats_li_ma_z` | `uint32_t n_on, uint32_t n_off, double alpha` | `double *out` | `li_ma_z` |
| `rm_physstats_li_ma_z_f32` | `uint32_t n_on, uint32_t n_off, float alpha` | `float *out` | `li_ma_z` |
| `rm_physstats_onoff_profile_b` | `uint32_t n_on, uint32_t n_off, double tau, double s` | `double *out` | `onoff_profile_b` |
| `rm_physstats_onoff_profile_b_f32` | `uint32_t n_on, uint32_t n_off, float tau, float s` | `float *out` | `onoff_profile_b` |
| `rm_physstats_onoff_q` | `uint32_t n_on, uint32_t n_off, double tau, double s` | `double *out` | `onoff_q` |
| `rm_physstats_onoff_q_f32` | `uint32_t n_on, uint32_t n_off, float tau, float s` | `float *out` | `onoff_q` |
| `rm_physstats_poisson_pmf` | `uint32_t n, double mu` | `double *out` | `poisson_pmf` |
| `rm_physstats_poisson_pmf_f32` | `uint32_t n, float mu` | `float *out` | `poisson_pmf` |
| `rm_physstats_poisson_cdf` | `uint32_t n, double mu` | `double *out` | `poisson_cdf` |
| `rm_physstats_poisson_cdf_f32` | `uint32_t n, float mu` | `float *out` | `poisson_cdf` |
| `rm_physstats_poisson_sf` | `uint32_t n, double mu` | `double *out` | `poisson_sf` |
| `rm_physstats_poisson_sf_f32` | `uint32_t n, float mu` | `float *out` | `poisson_sf` |
| `rm_physstats_cls_values` | `uint32_t n, double s, double b` | `double (*out)[3]` | `cls_values` |
| `rm_physstats_cls_values_f32` | `uint32_t n, float s, float b` | `float (*out)[3]` | `cls_values` |
| `rm_physstats_cls_upper_limit` | `uint32_t n, double b, double cl` | `double *out` | `cls_upper_limit` |
| `rm_physstats_cls_upper_limit_f32` | `uint32_t n, float b, float cl` | `float *out` | `cls_upper_limit` |
| `rm_physstats_cls_expected_limits` | `double b, double cl` | `double (*out)[5]` | `cls_expected_limits` |
| `rm_physstats_cls_expected_limits_f32` | `float b, float cl` | `float (*out)[5]` | `cls_expected_limits` |
| `rm_physstats_discovery_p_value` | `uint32_t n, double b` | `double (*out)[2]` | `discovery_p_value` |
| `rm_physstats_discovery_p_value_f32` | `uint32_t n, float b` | `float (*out)[2]` | `discovery_p_value` |
| `rm_physstats_lr_discovery_z` | `uint32_t n, double b` | `double *out` | `lr_discovery_z` |
| `rm_physstats_lr_discovery_z_f32` | `uint32_t n, float b` | `float *out` | `lr_discovery_z` |
| `rm_physstats_discovery_count` | `double b, double z` | `uint32_t *out` | `discovery_count` |
| `rm_physstats_discovery_count_f32` | `float b, float z` | `uint32_t *out` | `discovery_count` |
| `rm_physstats_fc_acceptance` | `double mu, double b, double cl` | `uint32_t (*out)[2]` | `fc_acceptance` |
| `rm_physstats_fc_acceptance_f32` | `float mu, float b, float cl` | `uint32_t (*out)[2]` | `fc_acceptance` |
| `rm_physstats_fc_interval` | `uint32_t n, double b, double cl, double step, double mu_max` | `double (*out)[2]` | `fc_interval` |
| `rm_physstats_fc_interval_f32` | `uint32_t n, float b, float cl, float step, float mu_max` | `float (*out)[2]` | `fc_interval` |
| `rm_physstats_upper_limit` | `uint32_t n, double cl` | `double *out` | `upper_limit` |
| `rm_physstats_upper_limit_f32` | `uint32_t n, float cl` | `float *out` | `upper_limit` |
| `rm_physstats_lower_limit` | `uint32_t n, double cl` | `double *out` | `lower_limit` |
| `rm_physstats_lower_limit_f32` | `uint32_t n, float cl` | `float *out` | `lower_limit` |
| `rm_physstats_central_interval` | `uint32_t n, double cl` | `double (*out)[2]` | `central_interval` |
| `rm_physstats_central_interval_f32` | `uint32_t n, float cl` | `float (*out)[2]` | `central_interval` |

Array elements follow Rust order: `[p, z]` for `p_value_from_q`,
`p_value_q_tilde`, and `discovery_p_value`; `[CLs+b, CLb, CLs]` for `cls_values`;
five limits at -2, -1, 0, +1, +2 standard deviations for `cls_expected_limits`;
`[n_low, n_high]` for `fc_acceptance`; and lower/upper endpoints for
`fc_interval` and `central_interval`. `poisson_sf(n, mu)` includes `n`:
it gives `P(N >= n)`.

| C utility | Arguments | Return value | Rust binding function |
|---|---|---|---|
| `rm_physstats_error_kind` | `int32_t code` | `int32_t` low-byte kind | `rm_physstats_error_kind` |
| `rm_physstats_error_kind_name` | `int32_t code` | `const char *` static kind name | `rm_physstats_error_kind_name` |
| `rm_physstats_version` | `void` | `const char *` static C library version | `rm_physstats_version` |

## Example

[C99 source](../capi/examples/example.c) uses five numerical modules, checks return
codes, passes both scalar and array output storage, and demonstrates optional
details. The final call deliberately supplies zero background and prints the
full code, kind, kind name, zero-based parameter position, field and reason.
The gate compiles static and shared variants and compares both outputs with the
following block. It skips this comparison when `cc` is unavailable.

<!-- expected output of capi/examples/example.c -->
```text
normal_sf(3) = 0.00134989803163009
asimov_discovery_z(10, 100) = 0.983991644756941
poisson_pmf(10, 3.2) = 0.00126472006343537
discovery_p_value(10, 3.2) = [0.00176188786818463, 2.91791749450578]
sidak_p_global_f32(0.01, 5) = 0.0490099
error: code=513 kind=1 name=invalid_input position=1 field=b reason=must be above 0
```
