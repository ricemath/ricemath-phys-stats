# pyrmathphysstats

This Python package calculates statistics for Poisson counting experiments.
It is for physicists, engineers and scientists who count events over a background.
It gives probabilities, Gaussian and Asimov significances, CLs limits, Feldman-Cousins intervals and Li-Ma on/off significance.
The methods come from the normal and Poisson distributions and from likelihood ratios.
A compiled Rust core does all the numerical work.

## Install

```sh
pip install pyrmathphysstats
```

The package supports CPython 3.11 and later.
One `abi3` wheel serves all these Python versions on a platform.
Wheels are available for these platforms:

- Linux x86_64 and aarch64 (manylinux and musllinux)
- macOS x86_64 and arm64
- Windows AMD64

The wheel has no runtime dependency. It uses only the Python standard library.
Read the [installation guide](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/python-notes.md).

## Example

This example uses 10 observed events over a known background of 3.2 expected events.
It calculates the exact Poisson p-value and its one-sided Gaussian significance.
It also calculates an Asimov significance and a classical upper limit.

```python
import pyrmathphysstats as stats

p, z = stats.discovery_p_value(10, 3.2)
print(f"p = {p:.6e}")
print(f"Z = {z:.4f}")
print(f"Asimov Z = {stats.asimov_discovery_z(10, 100):.4f}")
print(f"upper limit = {stats.upper_limit(0, 0.9):.4f}")
```

Output:

```text
p = 1.761888e-03
Z = 2.9179
Asimov Z = 0.9840
upper limit = 2.3026
```

## What you can calculate

Each function has a single-precision twin with the suffix `_f32`, for example `normal_sf_f32`.

- Gaussian p-values and significances: `normal_sf`, `normal_cdf`, `z_from_p`.
- Poisson probabilities: `poisson_pmf`, `poisson_cdf`, `poisson_sf`.
- Garwood confidence limits: `upper_limit`, `lower_limit`, `central_interval`.
- Asimov significance: `asimov_discovery_z`, `asimov_discovery_z_unc` (background uncertainty), `asimov_exclusion_z`.
- Observed count against a known background: `discovery_p_value`, `lr_discovery_z`, `discovery_count`.
- CLs limits and expected bands: `cls_values`, `cls_upper_limit`, `cls_expected_limits`.
- Feldman-Cousins intervals: `fc_acceptance`, `fc_interval`.
- Asymptotic profile likelihood: `p_value_from_q`, `p_value_q_tilde`, `cls_from_q`, `expected_cls_limit`.
- Li-Ma and on/off profile likelihood: `li_ma_z`, `onoff_profile_b`, `onoff_q`.
- Look-elsewhere effect: `gross_vitells_p_global`, `trials_factor`, `sidak_p_global`.

The [Python guide](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/python.md) gives the parameters and the result type of each function.

## Errors and number types

Each numerical failure raises a subclass of `PhysStatsError`.
`PhysStatsError` derives from `Exception`.

- `InvalidInputError` (also a `ValueError`): an argument is outside its domain.
- `NoValueError` (also an `ArithmeticError`): valid inputs have no representable result.
- `NullPointerError`: a failure at the C boundary.
- `PanicError` (also an `ArithmeticError`): the Rust core stopped with a panic.
- `UnknownError`: an error kind that the package does not know.

Each exception has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
If the ctypes fallback cannot load the C library, it raises `LibraryNotFoundError` (an `OSError`).

Functions without a suffix use 64-bit floats (C `double`, Rust `f64`).
The `_f32` twins round floating inputs to 32-bit floats (C `float`, Rust `f32`).
They return the result widened exactly to a Python `float`.
Counts `n`, `n_on` and `n_off` are unsigned 32-bit integers.
Integer-valued Python floats are accepted as counts.
A nonintegral or out-of-range count raises `ValueError` before the native call.
A wrong argument name or a wrong number of arguments raises `TypeError`.

## Accuracy

A validation report covers 30 functions in both float types.
Route O compares each result with mpmath at 60 digits.
Route X compares with scipy and numpy float64 where they are available.
The bound of each row is `|result - oracle| <= k * eps * scale`.
The reported worst values are measured errors, not a universal accuracy guarantee.
The Python package gives the same bits as the Rust core.
See the [validation report](https://github.com/ricemath/ricemath-phys-stats/blob/main/docs/validation-report.json).

## Rust core

The package calls the Rust crate [ricemath-phys-stats](https://crates.io/crates/ricemath-phys-stats).
The wheel holds a compiled pyo3 module. A ctypes layer over the C library is the fallback.
Both give the same results, function names and error classes.

## Licence

`MIT OR Apache-2.0`
