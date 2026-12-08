# pyrmathphysstats: notes for Python users

## Number types

A real argument takes a Python `float` or `int`.
A count (`n`, `n_on`, `n_off`) is an unsigned 32-bit integer.
A count can be an `int` or a `float` with a whole value.
Other counts raise `ValueError` before the calculation starts.

```python
import pyrmathphysstats as stats

assert stats.poisson_pmf(3.0, 2.5) == stats.poisson_pmf(3, 2.5)
try:
    stats.poisson_pmf(2.5, 2.5)
except ValueError as error:
    print(error)
```

## Single precision

Each function has a twin with the suffix `_f32`, for example `normal_sf_f32`.
The twin rounds real inputs to 32 bits and calculates in 32 bits.
It returns real results as a Python `float` with the exact 32-bit value.

```python
import pyrmathphysstats as stats

print(stats.normal_sf(3.0))
print(stats.normal_sf_f32(3.0))
```

## Sequences and buffers

Each function takes single numbers only.
It does not take a list, a tuple, an `array.array` or a `memoryview`.
Use a loop or a list comprehension for many values.
A function with more than one result returns a `tuple`.

```python
import pyrmathphysstats as stats

limits = [stats.upper_limit(n, 0.9) for n in (0, 1, 2)]
low, high = stats.central_interval(3, 0.68)
```

## NaN and infinity

A count that is NaN or infinite raises `ValueError`.
The Rust core checks the domain of each real argument.
For example, a NaN mean raises `InvalidInputError`.

```python
import pyrmathphysstats as stats

try:
    stats.poisson_pmf(1, float("nan"))
except stats.InvalidInputError as error:
    print(error.name, error.reason)
```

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

## Wrong argument types

A wrong type for a count raises `ValueError`.
A wrong type for a real argument raises `TypeError` in the `pyo3` module.
The `ctypes` layer raises `ctypes.ArgumentError` for it.

## Keyword arguments

You can give each argument by position or by name.
No argument has a default value.
A wrong name or a wrong number of arguments raises `TypeError`.

```python
import pyrmathphysstats as stats

print(stats.upper_limit(n=0, cl=0.9))
```

## Threads and the GIL

The `pyo3` module releases the GIL during the calculation.
The `ctypes` layer also releases it during each call of the C library.
The library keeps no state, so threads can call it at the same time.

```python
from concurrent.futures import ThreadPoolExecutor

import pyrmathphysstats as stats

with ThreadPoolExecutor() as executor:
    values = list(executor.map(stats.normal_sf, [1.0, 2.0, 3.0]))
```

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

```python
import pyrmathphysstats as stats

p, z = stats.discovery_p_value(10, 3.2)
cls_sb, cls_b, cls = stats.cls_values(2, 1.0, 1.5)
```

## The list of names

`__all__` has only the first 32 function names.
The list `PART_TWO` has the other 28 names.
Thus `from pyrmathphysstats import *` does not import all functions.
Use `import pyrmathphysstats as stats`.

```python
import pyrmathphysstats as stats

print(len(stats.__all__), len(stats.PART_TWO), "upper_limit" in stats.__all__)
```

## Equal results

The package gives the same bits as the Rust core.
The attribute `__version__` holds the version string.
