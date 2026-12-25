# pyrmathphysstats: notes for Python users

## Number types

A real argument takes a Python `float` or `int`.
A count (`n`, `n_on`, `n_off`) is an unsigned 32-bit integer.
A count can be an `int` or a `float` with a whole value.
Other counts, and wrong types for a count, raise `ValueError` before the calculation starts.
A wrong type for a real argument raises `TypeError` in the `pyo3` module.
The `ctypes` layer raises `ctypes.ArgumentError` for it.

```python
import pyrmathphysstats as stats

assert stats.poisson_pmf(3.0, 2.5) == stats.poisson_pmf(3, 2.5)
```

## Single precision

Each function has a twin with the suffix `_f32`, for example `normal_sf_f32`.
The twin rounds real inputs to 32 bits and calculates in 32 bits.
It returns real results as a Python `float` with the exact 32-bit value.

## Sequences and buffers

Each function takes single numbers only.
It does not take a list, a tuple, an `array.array` or a `memoryview`.
Use a loop or a list comprehension for many values.
A function with more than one result returns a `tuple`.

## NaN and infinity

A count that is NaN or infinite raises `ValueError`.
The Rust core checks the domain of each real argument.
For example, a NaN mean raises `InvalidInputError`.

## Exceptions

All calculation errors are subclasses of `PhysStatsError`, which derives from `Exception`.

| Python class | C status kind | Rust error | Also a subclass of |
|---|---|---|---|
| `InvalidInputError` | 1 | `Error::InvalidInput` | `ValueError` |
| `NoValueError` | 2 | `Error::NoValue` | `ArithmeticError` |
| `NullPointerError` | 3 | none (C boundary) | no other class |
| `PanicError` | 4 | none (a Rust panic) | `ArithmeticError` |
| `UnknownError` | 5 or unknown | any other error | no other class |

Each exception has `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
`position` is the zero-based position of the bad argument, or `None`.

```python
import pyrmathphysstats as stats

try:
    stats.discovery_p_value(10, 0.0)
except stats.PhysStatsError as error:
    print(error.kind_name, error.name, error.position)
```

## Keyword arguments

You can give each argument by position or by name.
No argument has a default value.
A wrong name or a wrong number of arguments raises `TypeError`.

## Threads and the GIL

The `pyo3` module releases the GIL during the calculation.
The `ctypes` layer also releases it during each call of the C library.
The library keeps no state, so threads can call it at the same time.

## The backend in use

The package uses the compiled `pyo3` module when Python can import it.
If not, it uses the `ctypes` layer over the C library.
Both have the same function names, results and error class names.
This code shows the module in use:

```python
import pyrmathphysstats as stats

print(stats.PhysStatsError.__module__)
```

The result is `pyrmathphysstats._native_pyo3` or `pyrmathphysstats._errors`.

## Differences from the Rust API

- Function names and parameter names are the same.
- Rust selects the precision with a generic type, but Python uses the `_f32` suffix.
- Rust returns a `Result`, but Python returns the value or raises an exception.
- Rust returns an array for more than one value, but Python returns a `tuple`.
- `fc_acceptance` returns two `int` counts, and `discovery_count` returns one `int`.

## The list of names

`__all__` has only the first 32 function names.
The list `PART_TWO` has the other 28 names.
Thus `from pyrmathphysstats import *` does not import all functions.
Use `import pyrmathphysstats as stats`.

## Uncertain inputs

A function that has a C `_propagate` entry accepts objects with `nominal` and `std_dev`.
The plain path runs first; the attributes are read only after it rejects an argument.
The result is `value + sum(g[i] * (x[i] - x[i].nominal))`, built with the operators of the caller's type.
The ctypes layer does this; the pyo3 module does not yet.

## Source package and free-threaded Python

`maturin sdist` builds the source package. It holds the Rust sources of the root crate, `capi/` and `python/pyo3/`, and it holds no built C library: `python/pyo3/src/keep.rs` (made by `tools/gen_keep.py`) keeps every C export in the pyo3 module file, and the ctypes layer loads that file as its last choice.
Free-threaded Python (3.14t) cannot use `abi3` wheels, so the job `freethreaded` of `wheels.yml` builds with `--no-default-features --features free-threaded`; the module then declares `gil_used = false`.
The artifacts of both jobs are named `extra-...`, and the job `publish` takes only `wheels-*`.
