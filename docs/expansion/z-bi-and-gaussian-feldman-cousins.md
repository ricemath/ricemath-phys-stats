# Binomial on/off significance and Gaussian Feldman-Cousins interval (Rust)

This note is for later tasks that port the functions to other languages. All functions are generic
over `T: Float` (`f64` and `f32`), `no_std`, with no allocation. The error type is `Error`.

## Signatures

```rust
// src/onoff.rs
pub fn onoff_p_bi<T: Float>(n_on: u32, n_off: u32, tau: T) -> Result<T, Error>
pub fn onoff_z_bi<T: Float>(n_on: u32, n_off: u32, tau: T) -> Result<T, Error>
// src/fc_gauss.rs
pub fn fc_gauss_acceptance<T: Float>(m: T, cl: T) -> Result<[T; 2], Error>
pub fn fc_gauss_interval<T: Float>(x: T, cl: T) -> Result<[T; 2], Error>
pub fn fc_gauss_interval_sigma<T: Float>(x: T, sigma: T, cl: T) -> Result<[T; 2], Error>
```

`onoff_p_bi` is `I_rho(n_on, 1 + n_off)` with `rho = 1 / (1 + tau)`; `n_on = 0` gives 1.
`onoff_z_bi` gives `Z = sqrt(2) erfinv(1 - 2 p)` from the smaller tail; `n_on = 0` is `NoValue`.
`fc_gauss_interval(x, cl)` has a standard deviation of 1; `fc_gauss_interval_sigma` scales `x` and the result.

## Measured accuracy

The tolerances below are the ones that `tests/z_bi_fc_gauss.rs` asserts against the mpmath rows of
`tests/data/z_bi_fc_gauss.tsv` (made by `tools/oracle/gen_z_bi_fc_gauss.py`, which shares no code with the
crate; exact fractions for `n_on + n_off <= 60`).

| Function | Tolerance |
|---|---|
| `onoff_p_bi` | relative 1e-11 |
| `onoff_z_bi` | 1e-11 times the larger of 1 and the value |
| `fc_gauss_acceptance`, `fc_gauss_interval` | 1e-10 times the larger of 1 and the value |
| coverage of the acceptance range | 1e-12 |

## What was left out, and why

- Real (non-integer) `n_off`: the task allows it only where the method holds; the binomial sum needs whole counts.
- `_u`, `_propagate` forms: no first-order rule is written. The p-value and the Feldman-Cousins ends
  are not smooth in the counts and at the boundary `x = 0`; `docs/uncertainty-scope.md` lists each function as out of scope.
- `_f32` forms: the functions are generic over `T`, so `f32` works; a separate `_f32` name exists only for the uncertain forms.
- Go, C, and other languages: a later task ports the functions; the `Not in this language:` lines name them.
