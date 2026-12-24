# Python interface

## Status

`python/pyrmathphysstats` is the package `pyrmathphysstats` for Python 3.11 and later.
The wheel uses the compiled pyo3 module `pyrmathphysstats._native_pyo3` (abi3, one
`cp311-abi3-<platform>` wheel for every CPython 3.11+), and the ctypes layer is the fallback:
`import pyrmathphysstats` uses the pyo3 module when it imports, else the ctypes layer over the C
library (`_native.py`, `_functions.py`, `_errors.py`). Both expose all 30 numerical functions in
double and single precision with the same names, signatures and error classes.
Its runtime uses only the Python standard library; the development tests use pytest.

## Install

```sh
pip install pyrmathphysstats
```

```python
import pyrmathphysstats
```

The package supports CPython 3.11 and later. Wheels are available for Linux (x86_64, aarch64;
manylinux and musllinux), macOS (x86_64, arm64) and Windows (AMD64).

To build the wheel from source (needs cargo and maturin; `python/pyproject.toml` sets
`bindings = "pyo3"` and `module-name = "pyrmathphysstats._native_pyo3"`):

```sh
cd python && maturin build --release --offline --locked --out ../target/wheels
```

The wheel holds the pyo3 extension and the ctypes layer files. It does not carry the C library:
the ctypes fallback loads it from `RICEMATH_PHYS_STATS_LIB` or the checkout (see Setup).

`.github/workflows/wheels.yml` builds the Linux (x86_64, aarch64; manylinux and musllinux),
macOS (x86_64, arm64) and Windows (AMD64) wheels with maturin-action, and runs the replay test
through the pyo3 module on each platform that can run it. It has no publish step and no secret.

## pyo3 and ctypes

A ctypes call converts each argument and the error detail struct in Python; a pyo3 call does
this in compiled code, so the per-call overhead is lower. The numbers are the same: both call
the same Rust functions, and the gate replays every fixture line through the installed wheel
with equal bits for f64 and f32.

## Why ctypes

The standard-library `ctypes` interface calls the existing C ABI without a Python
extension build or another numerical implementation. The Rust core performs all
numerical work through `libm`. Keep the package and C library from the same checkout.
See [the C API](c-api.md) for the ABI, ownership rules and status codes.

## Setup

From the checkout root, build the shared C library and run the example:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-phys-stats-capi
PYTHONPATH=python python3 python/examples/example.py
```

Without `RICEMATH_PHYS_STATS_LIB`, the loader uses the library in `_lib/` next to
`_native.py` (an installed wheel); otherwise it searches `target/release/` in this checkout for
`libricemath_phys_stats_capi.so` on Linux, `libricemath_phys_stats_capi.dylib`
on macOS, or `ricemath_phys_stats_capi.dll` on Windows. To select a library
explicitly, set `RICEMATH_PHYS_STATS_LIB` before importing the package:

```sh
PYTHONPATH=python RICEMATH_PHYS_STATS_LIB="$PWD/target/release/libricemath_phys_stats_capi.so" \
  python3 python/examples/example.py
```

`RICEMATH_PHYS_STATS_LIB` selects the native library; `PYTHONPATH=python` makes
the checkout package importable. Relative library paths resolve from the current
working directory. A load failure raises `LibraryNotFoundError` (an `OSError`)
with the configured path, the installed wheel library and the checkout default. A checkout
run needs no package installation.

## API

Use `import pyrmathphysstats as stats`, then call functions as attributes of
`stats`. Parameters accept positional or keyword arguments with the names below.
The current `__all__` lists the first 32 numerical names; the remaining 28 are
available as module attributes and listed in `PART_TWO`. The table covers both.
`__version__` is the version string returned by `rm_physstats_version`.

Unsuffixed functions pass floating inputs and outputs as C `double` (Rust `f64`).
The `_f32` twins round floating inputs to C `float` (Rust `f32`) and return the
result widened exactly to Python `float`. Counts `n`, `n_on`, and `n_off` are
unsigned 32-bit integers in both precisions. Integer-valued Python floats are
accepted as counts; nonintegral or out-of-uint32 counts raise `ValueError` before
the native call. Wrong argument names or arity raise `TypeError`. The core checks
its stricter count limit and mathematical domains; see [the specs](../spec/).

| Python function | C function | Parameters | Python result |
|---|---|---|---|
| `asimov_discovery_z` | `rm_physstats_asimov_discovery_z` | `s b` | `float` |
| `asimov_discovery_z_f32` | `rm_physstats_asimov_discovery_z_f32` | `s b` | `float` |
| `asimov_discovery_z_unc` | `rm_physstats_asimov_discovery_z_unc` | `s b sigma_b` | `float` |
| `asimov_discovery_z_unc_f32` | `rm_physstats_asimov_discovery_z_unc_f32` | `s b sigma_b` | `float` |
| `asimov_exclusion_z` | `rm_physstats_asimov_exclusion_z` | `s b` | `float` |
| `asimov_exclusion_z_f32` | `rm_physstats_asimov_exclusion_z_f32` | `s b` | `float` |
| `normal_sf` | `rm_physstats_normal_sf` | `z` | `float` |
| `normal_sf_f32` | `rm_physstats_normal_sf_f32` | `z` | `float` |
| `normal_cdf` | `rm_physstats_normal_cdf` | `z` | `float` |
| `normal_cdf_f32` | `rm_physstats_normal_cdf_f32` | `z` | `float` |
| `z_from_p` | `rm_physstats_z_from_p` | `p` | `float` |
| `z_from_p_f32` | `rm_physstats_z_from_p_f32` | `p` | `float` |
| `p_value_from_q` | `rm_physstats_p_value_from_q` | `q` | `tuple[float, float]` |
| `p_value_from_q_f32` | `rm_physstats_p_value_from_q_f32` | `q` | `tuple[float, float]` |
| `p_value_q_tilde` | `rm_physstats_p_value_q_tilde` | `q mu_over_sigma` | `tuple[float, float]` |
| `p_value_q_tilde_f32` | `rm_physstats_p_value_q_tilde_f32` | `q mu_over_sigma` | `tuple[float, float]` |
| `cls_from_q` | `rm_physstats_cls_from_q` | `q q_asimov` | `float` |
| `cls_from_q_f32` | `rm_physstats_cls_from_q_f32` | `q q_asimov` | `float` |
| `expected_cls_limit` | `rm_physstats_expected_cls_limit` | `sigma cl n_sigma` | `float` |
| `expected_cls_limit_f32` | `rm_physstats_expected_cls_limit_f32` | `sigma cl n_sigma` | `float` |
| `gross_vitells_p_global` | `rm_physstats_gross_vitells_p_global` | `q n_ref q_ref` | `float` |
| `gross_vitells_p_global_f32` | `rm_physstats_gross_vitells_p_global_f32` | `q n_ref q_ref` | `float` |
| `trials_factor` | `rm_physstats_trials_factor` | `q n_ref q_ref` | `float` |
| `trials_factor_f32` | `rm_physstats_trials_factor_f32` | `q n_ref q_ref` | `float` |
| `sidak_p_global` | `rm_physstats_sidak_p_global` | `p_local trials` | `float` |
| `sidak_p_global_f32` | `rm_physstats_sidak_p_global_f32` | `p_local trials` | `float` |
| `li_ma_z` | `rm_physstats_li_ma_z` | `n_on n_off alpha` | `float` |
| `li_ma_z_f32` | `rm_physstats_li_ma_z_f32` | `n_on n_off alpha` | `float` |
| `onoff_profile_b` | `rm_physstats_onoff_profile_b` | `n_on n_off tau s` | `float` |
| `onoff_profile_b_f32` | `rm_physstats_onoff_profile_b_f32` | `n_on n_off tau s` | `float` |
| `onoff_q` | `rm_physstats_onoff_q` | `n_on n_off tau s` | `float` |
| `onoff_q_f32` | `rm_physstats_onoff_q_f32` | `n_on n_off tau s` | `float` |
| `poisson_pmf` | `rm_physstats_poisson_pmf` | `n mu` | `float` |
| `poisson_pmf_f32` | `rm_physstats_poisson_pmf_f32` | `n mu` | `float` |
| `poisson_cdf` | `rm_physstats_poisson_cdf` | `n mu` | `float` |
| `poisson_cdf_f32` | `rm_physstats_poisson_cdf_f32` | `n mu` | `float` |
| `poisson_sf` | `rm_physstats_poisson_sf` | `n mu` | `float` |
| `poisson_sf_f32` | `rm_physstats_poisson_sf_f32` | `n mu` | `float` |
| `cls_values` | `rm_physstats_cls_values` | `n s b` | `tuple[float, float, float]` |
| `cls_values_f32` | `rm_physstats_cls_values_f32` | `n s b` | `tuple[float, float, float]` |
| `cls_upper_limit` | `rm_physstats_cls_upper_limit` | `n b cl` | `float` |
| `cls_upper_limit_f32` | `rm_physstats_cls_upper_limit_f32` | `n b cl` | `float` |
| `cls_expected_limits` | `rm_physstats_cls_expected_limits` | `b cl` | `tuple[float, float, float, float, float]` |
| `cls_expected_limits_f32` | `rm_physstats_cls_expected_limits_f32` | `b cl` | `tuple[float, float, float, float, float]` |
| `discovery_p_value` | `rm_physstats_discovery_p_value` | `n b` | `tuple[float, float]` |
| `discovery_p_value_f32` | `rm_physstats_discovery_p_value_f32` | `n b` | `tuple[float, float]` |
| `lr_discovery_z` | `rm_physstats_lr_discovery_z` | `n b` | `float` |
| `lr_discovery_z_f32` | `rm_physstats_lr_discovery_z_f32` | `n b` | `float` |
| `discovery_count` | `rm_physstats_discovery_count` | `b z` | `int` |
| `discovery_count_f32` | `rm_physstats_discovery_count_f32` | `b z` | `int` |
| `fc_acceptance` | `rm_physstats_fc_acceptance` | `mu b cl` | `tuple[int, int]` |
| `fc_acceptance_f32` | `rm_physstats_fc_acceptance_f32` | `mu b cl` | `tuple[int, int]` |
| `fc_interval` | `rm_physstats_fc_interval` | `n b cl step mu_max` | `tuple[float, float]` |
| `fc_interval_f32` | `rm_physstats_fc_interval_f32` | `n b cl step mu_max` | `tuple[float, float]` |
| `upper_limit` | `rm_physstats_upper_limit` | `n cl` | `float` |
| `upper_limit_f32` | `rm_physstats_upper_limit_f32` | `n cl` | `float` |
| `lower_limit` | `rm_physstats_lower_limit` | `n cl` | `float` |
| `lower_limit_f32` | `rm_physstats_lower_limit_f32` | `n cl` | `float` |
| `central_interval` | `rm_physstats_central_interval` | `n cl` | `tuple[float, float]` |
| `central_interval_f32` | `rm_physstats_central_interval_f32` | `n cl` | `tuple[float, float]` |

Tuple order is `(p, Z)` for `p_value_from_q`, `p_value_q_tilde` and
`discovery_p_value`; `(CLs+b, CLb, CLs)` for `cls_values`; limits at -2, -1, 0,
+1, +2 standard deviations for `cls_expected_limits`; `(low, high)` for
`central_interval`, `fc_acceptance` and `fc_interval`. `fc_acceptance` returns
integer counts, and `discovery_count` returns an integer count.

Every native numerical failure raises a subclass of `PhysStatsError`:

| Python class | C kind | Additional base class |
|---|---|---|
| `InvalidInputError` | 1: `invalid_input` | `ValueError` |
| `NoValueError` | 2: `no_value` | `ArithmeticError` |
| `NullPointerError` | 3: `null_pointer` | `PhysStatsError` only |
| `PanicError` | 4: `panic` | `ArithmeticError` |
| `UnknownError` | 5 or an unrecognized kind | `PhysStatsError` only |

`PhysStatsError` derives from `Exception`. The wrapper supplies valid output
pointers; `NullPointerError` describes a failure at the C boundary. The default
C build catches unwinding Rust panics as `PanicError`.

| Exception field | Python type | Meaning |
|---|---|---|
| `status` | `int` | Full C code: kind + 256 times the one-based parameter position |
| `kind` | `int` | Low-byte error kind from `rm_physstats_error_kind` |
| `kind_name` | `str` | Name from `rm_physstats_error_kind_name` |
| `name` | `str` | Core argument name, possibly empty |
| `reason` | `str` | Explanation copied from the C detail struct |
| `position` | `int` or `None` | Zero-based argument position, or no associated argument |
| `expected`, `found`, `index` | `int`, if present | Optional integer details indicated by the C mask |
| `expected_value`, `found_value` | `float`, if present | Optional floating details indicated by the C mask |

Only mask-selected numeric attributes exist. Current core errors carry text only.
Exceptions copy their detail fields, so later calls cannot overwrite them.

## Numbers with uncertainty

The sections above describe plain calls. They keep their signatures, errors and result bits, and
`pyrmathuncertain` is not imported for them. In the uncertain call, an object with `nominal` and
`std_dev` takes the place of a real input; the function name and the order of the inputs stay the same:

| Plain call | Uncertain call |
|---|---|
| `stats.asimov_discovery_z(10, 100)` | `stats.asimov_discovery_z(Measured(10, 0.5), 100)` |

Every in-scope function of [the scope page](uncertainty-scope.md) accepts it in both precisions; counts
stay plain. The nominal value has the bits of the plain result. Two calls that use one uncertain input
give a difference with the combined derivative's `std_dev`. Errors name the input or `std_dev`, and
`NearLimitWarning` names the input near a corner or limit. The runnable example with the `Measured` class is
in [the Python README](../python/README.md#numbers-with-uncertainty). The test
[`tests/test_bdd_physstats_delivery.py`](../tests/test_bdd_physstats_delivery.py) runs it.

## Threads

The C library has no stored state. Every Python call creates its own output and
error detail struct. `ctypes.CDLL` releases the Python interpreter lock during
the native call, so separate threads can call the library concurrently.
[The thread test](../python/tests/test_threads.py) uses eight workers to run every
native replay record four times in both precisions. It compares each value's
bits and each exception's class, `status` and `name` with a serial run, and
requires completion within 20 seconds. This checks correctness, not speedup.

## Equal bits

The binding does no numerical calculation. Unsuffixed results retain the Rust
core's f64 bits. Single-precision results retain the f32 value, widened exactly
to Python float. Compare packed binary representations when testing equality of
bits: decimal output and ordinary equality cannot distinguish all representations,
such as positive and negative zero. Integer results remain Python integers.

[The fixture replay](../python/tests/test_replay.py) reads native Rust results
from `RICEMATH_PHYS_STATS_RESULTS` and compares values, status codes and argument
names for every record. The gate generates that stream, then runs all Python
tests. Oracle fixtures remain generated independently of the binding.

## Example

[The Python source](../python/examples/example.py) prints the same lines and
formats as [the C example](../capi/examples/example.c), including the deliberate
zero-background error. Run it with the setup command above.
[The example test](../python/tests/test_example.py) runs it in a subprocess,
compares its output with this block and the block in [the C guide](c-api.md),
and checks that the API table covers every name in `__all__` and all 60 functions.

<!-- expected output of python/examples/example.py -->
```text
normal_sf(3) = 0.00134989803163009
asimov_discovery_z(10, 100) = 0.983991644756941
poisson_pmf(10, 3.2) = 0.00126472006343537
discovery_p_value(10, 3.2) = [0.00176188786818463, 2.91791749450578]
sidak_p_global_f32(0.01, 5) = 0.0490099
error: code=513 kind=1 name=invalid_input position=1 field=b reason=must be above 0
```
