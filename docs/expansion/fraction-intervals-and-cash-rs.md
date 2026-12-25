# Fractions, beta function, Cash and W statistics (Rust)

This note is for later tasks that port the functions to other languages. All functions are generic
over `T: Float` (`f64` and `f32`), `no_std`, with no allocation. The error type is `Error`.

## Signatures

```rust
// src/beta.rs
pub fn beta_cdf<T: Float>(x: T, a: T, b: T) -> Result<T, Error>
pub fn beta_quantile<T: Float>(p: T, a: T, b: T) -> Result<T, Error>
// src/fraction.rs
pub fn fraction_interval_bayes<T: Float>(k: u32, n: u32, cl: T, prior_a: T, prior_b: T) -> Result<[T; 2], Error>
pub fn fraction_median_bayes<T: Float>(k: u32, n: u32, prior_a: T, prior_b: T) -> Result<T, Error>
pub fn fraction_interval_exact<T: Float>(k: u32, n: u32, cl: T) -> Result<[T; 2], Error>
pub fn fraction_interval_wilson<T: Float>(k: u32, n: u32, cl: T) -> Result<[T; 2], Error>
// src/cash.rs
pub fn cash<T: Float>(counts: &[u32], model: &[T]) -> Result<T, Error>
pub fn cstat<T: Float>(counts: &[u32], model: &[T]) -> Result<T, Error>
pub fn cstat_expected<T: Float>(model: &[T]) -> Result<[T; 2], Error>
pub fn wstat<T: Float>(on_counts: &[u32], off_counts: &[u32], tau: T, model_signal: &[T]) -> Result<T, Error>
```

## Measured accuracy

The tolerances below are the ones that `tests/fraction_cash.rs` asserts against the mpmath rows of
`tests/data/fraction_cash.tsv` (made by `tools/oracle/gen_fraction_cash.py`, which shares no code with the crate).

| Function | Tolerance (relative, plus a small absolute part) |
|---|---|
| `beta_cdf`, including a = 500000, b = 500001 | 1e-9 |
| `beta_quantile` | 1e-12 |
| `fraction_interval_bayes`, `fraction_median_bayes` | 1e-11 |
| `fraction_interval_exact`, `fraction_interval_wilson` | 1e-10 |
| `cstat_expected` | 1e-9 |
| `cash`, `cstat` | 1e-13 |
| `wstat` | 1e-12 |

The Bayesian interval with a uniform prior reproduces the printed row n = 10 of Cameron 2011, Table 1, at
c = 0.683 within 0.0006 for k = 0 to 10.

## Left out, with the reason

- Versions with uncertainty (`_u`, `_propagate`) and `_f32` copies are not added: no first-order rule is
  written in this task. `docs/uncertainty-scope.md` lists each function as out of scope with this reason.
  The generic `T: Float` form already covers `f32`.
- The C API, Python, Java and other language ports are later tasks.

## Languages that have the functions now

All ten functions, each in `double` and `float`, are in:

- C (`capi/`, header `capi/include/ricemath_physstats.h`). The four array functions (`cash`, `cstat`,
  `cstat_expected`, `wstat`) take a pointer and a length `len`; the arrays have the same length.
  `cstat_expected` writes `[mean, variance]`. No function takes a callback.
- C# (`csharp/src/FractionCash.cs`), Java (`java/.../PhysStats.java`) and Python (the ctypes module
  `python/pyrmathphysstats/_fraction_cash.py`).

- R (`r/`, the `.Call` wrappers in `r/src/wrap.c`; each function has `single = TRUE`). The vector inputs are
  checked for equal length in R before the C call.

- WebAssembly (`wasm/`): the numbered table of `wasm/src/lib.rs` has the six scalar functions now (numbers 30
  to 35: `beta_cdf`, `beta_quantile`, `fraction_interval_bayes`, `fraction_median_bayes`,
  `fraction_interval_exact`, `fraction_interval_wilson`), in the order of the C exports, with the wrapper
  `wasm/js/phys-stats.js`, the types and the README examples (36 functions). The four array functions of
  Cash and W are not in the wasm table (no export of the C library for the table). The wasm replay has no
  fixture rows for numbers 30 to 35 in `tests/fixtures/cases.tsv`; their reference rows are the file
  `tests/data/fraction_cash.tsv`.

- Fortran (`fortran/`, generated from the C header by `fortran/generate.py`; test `fortran/test/fraction_cash.f90`
  reads `tests/data/fraction_cash.tsv`). The four array functions take assumed-shape arrays; the wrapper
  passes the length and rejects arrays of different length.

- COBOL (`cobol/`, generated dispatch; the replay `cobol/test/replay.cob` reads `tests/data/fraction_cash.tsv`).
  The six scalar functions only. The four array functions (`cash`, `cstat`, `cstat_expected`, `wstat`) are not
  offered: a COBOL program has no array argument that a C call takes with its length. The COBOL page names them
  under "Not in this language" with this reason.

Not yet in: the pyo3 module of Python, Perl, the array functions of MATLAB and Octave, the Excel XLL, Go, Ada, JavaScript.
Each page of those languages lists the ten names under "Not in this language" until its port is done. No Rust fault was found.

## Sources

Cameron 2011, arXiv:1012.0566 (Eq. 2, 3, 5 to 8, Table 1, Section 3), file `docs/sources/arxiv-1012.0566.pdf`,
row in `PROVENANCE.md`. The file is not in the published package (the `include` list of `Cargo.toml` has no
`docs/`). All other functions are derived from their definitions.

## Languages that have the functions now

- Go: all ten functions (`go/beta.go`, `go/fraction.go`, `go/cash.go`), tested against `tests/data/fraction_cash.tsv`.
- Ada: all ten functions (`ada/src/ricemath_phys_stats-beta.ads`, `-fraction.ads`, `-cash.ads`), tested against `tests/data/fraction_cash.tsv` in `Float` form only for the error cases and in `Long_Float` form for the rows. The Ada port has no `ln Gamma`; the Stirling remainder below 15 uses the recurrence of `ln Gamma`.
- WebAssembly, JavaScript and the Excel add-in: none of the ten functions. The wrapper and the add-in reach the core only through the C library (`capi/`), which has no entry for them, and a row of this task may not edit `capi/` or `src/`. A later task adds the C entries first; then the numbered table of `wasm/src/lib.rs`, `wasm/js/phys-stats.js` and `excel/src/` follow.
