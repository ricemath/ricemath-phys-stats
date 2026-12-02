# Compute Li-Ma significance and on/off profile likelihood

Compute signed Li-Ma significance Z in Gaussian standard deviations (sigma) for source and background region counts, or profile the on/off background and evaluate a signal likelihood ratio. Run the example as a function body returning `Result<(), Error>`.

## Compute significance and profile a proposed signal

```rust
use ricemath_phys_stats::{Error, li_ma_z, onoff_profile_b, onoff_q};

let n_on = 15; // Observed source-region events.
let n_off = 40; // Observed background-region events.
let alpha = 0.25_f64; // Scales the off-region mean to on-region background.
let tau = 1.0 / alpha; // Off-region mean = tau * on-region background.
let s = 5.0; // Proposed expected on-region signal events.
let z = li_ma_z(n_on, n_off, alpha)?;
let b = onoff_profile_b(n_on, n_off, tau, s)?;
let q = onoff_q(n_on, n_off, tau, s)?;
let q_zero = onoff_q(n_on, n_off, tau, 0.0)?;
println!("Li-Ma Z={z} sigma; profiled background={b} events; q(s)={q}");
assert!(z > 0.0 && b > 0.0 && q >= 0.0);
assert!((z * z - q_zero).abs() <= 64.0 * f64::EPSILON * q_zero);
Ok::<(), Error>(())
```

## Inputs and units

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `n_on`, `n_off` | Observed events | `u32`, `[0, MAX_COUNT = 1_000_000]` | `InvalidInput` |
| `alpha` for `li_ma_z` | Dimensionless exposure ratio | Finite, positive | `InvalidInput` |
| `tau` for profile functions | Dimensionless inverse ratio | Finite, positive | `InvalidInput` |
| `s` for profile functions | Expected on-region signal events | Finite, nonnegative | `InvalidInput` |

The model is `n_on ~ Pois(s + b)` and `n_off ~ Pois(tau * b)`. `onoff_profile_b` returns an on-region background mean in expected events; `onoff_q` returns dimensionless `q(s)`. See the [spec](../../spec/onoff.yaml) and [rustdoc](../../src/onoff.rs).

## Handle errors

Propagate `Error` with `?`, or display it to identify the first invalid argument.
`NoValue` reports a nonfinite significance, profiled background or likelihood-ratio result, or a nonpositive fitted expectation for a positive count. Check input magnitudes and report unavailable results rather than substituting zero.

## Accuracy on validated inputs ([report](../validation-report.json))

| Function | f64 | f32 |
|---|---|---|
| `li_ma_z` | 1.000e6 | 1.678e6 |
| `onoff_profile_b` | 7.040e-1 | 1.093e0 |
| `onoff_q` | 3.095e9 | 8.389e6 |

Table values are worst errors in `eps * scale` units. `eps` is machine epsilon; `scale` is the fixture scale. Near balance or the fitted signal, rounding gives large relative errors. These are fixture maxima, not universal bounds; each row uses `k * eps * scale` ([PLAN](../../PLAN.md)).

## Pitfalls with exposure ratios and deficits

- `alpha` scales the off-region background to the on region: `b = alpha * E[n_off]`. The profile functions take its reciprocal, `tau = 1 / alpha`.
- Li-Ma Z is negative for a deficit, positive for an excess, and zero when both counts are zero.
- `q(s)` is a likelihood-ratio statistic, not signed Z; it is zero at `s = n_on - n_off / tau` when that signal is nonnegative.
- Background is estimated from the off region. Use observed-count significance only when background is known separately.
- Prefer `f64` when cancellation near balance matters; neither float type eliminates uncertainty from rounded exposure ratios.

## Related tasks and functions

- [Observed-count significance](observed-count-significance.md) tests a count over known background.
- [Asymptotic p-values](asymptotic-profile-likelihood-p-values.md) requires supplied statistics with the stated half-chi-square assumptions.
- [Choose a function](index.md#which-function-do-i-need).
