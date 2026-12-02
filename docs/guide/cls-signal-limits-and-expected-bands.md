# Compute CLs signal limits and expected bands

Compute a CLs upper limit on expected signal events, or background-only median limits and sigma bands, using the Poisson counting method cited to Read. Run the example as a function body returning `Result<(), Error>`.

## Compute an observed limit and expected bands

```rust
use ricemath_phys_stats::{Error, cls_expected_limits, cls_upper_limit, cls_values};

let n = 3; // Observed events.
let b = 2.0_f64; // Expected background events.
let cl = 0.9; // Fractional confidence level.
let upper = cls_upper_limit(n, b, cl)?;
let [signal_background, background, ratio] = cls_values(n, upper, b)?;
let [minus_two, minus_one, median, plus_one, plus_two] = cls_expected_limits(b, cl)?;
println!("Signal limit={upper} events; CLs+b={signal_background}, CLb={background}, CLs={ratio}");
println!("Expected bands: {minus_two}, {minus_one}, {median}, {plus_one}, {plus_two}");
assert!((ratio - (1.0 - cl)).abs() <= 32.0 * f64::EPSILON);
assert!(minus_two <= minus_one && minus_one <= median);
assert!(median <= plus_one && plus_one <= plus_two);
Ok::<(), Error>(())
```

## Inputs and units

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `n` | Observed events | `u32`, `[0, MAX_COUNT = 1_000_000]` | `InvalidInput` |
| `s` for `cls_values` | Expected signal events | Finite, `s >= 0`; `s + b <= MAX_MEAN` | `InvalidInput` |
| `b` | Expected background events | Finite, `[0, MAX_MEAN = 10_000_000]`; positive for expected limits | `InvalidInput` |
| `cl` | Dimensionless fraction | Finite, `(0, 1)` | `InvalidInput` |

The output order of `cls_values` is `[CLs+b, CLb, CLs]`. Limits are expected signal counts. Domains and formulas: [CLs spec](../../spec/cls.yaml), [rustdoc](../../src/cls.rs).

## Handle errors

Propagate `Error` with `?`, or display it to identify the first invalid argument.
`NoValue` reports a background CDF below the type's smallest positive normal value, a failed root search, or an expected quantile count above `MAX_COUNT`. Report an unavailable limit rather than a numerical bound.

## Accuracy on validated inputs ([report](../validation-report.json))

| Function | f64 | f32 |
|---|---|---|
| `cls_values` | 4.052e0 | 1.239e1 |
| `cls_upper_limit` | 2.218e0 | 4.551e0 |
| `cls_expected_limits` | 5.814e0 | 6.916e0 |

Table values are worst errors in `eps * scale` units. `eps` is machine epsilon; `scale` is the fixture scale. These are fixture maxima, not universal bounds. Each row uses `k * eps * scale`; [PLAN](../../PLAN.md) explains validation.

## Pitfalls with tails and expected bands

- CLs uses inclusive lower tails: `P(N <= n; s + b) / P(N <= n; b)`. Zero signal gives CLs equal to one.
- Pass `cl`, not `1 - cl`; the upper limit solves `CLs = 1 - cl`.
- Expected limits use Poisson quantile counts ordered at minus two, minus one, zero, plus one and plus two Gaussian standard deviations. Discrete counts can give equal neighboring limits.
- Zero background is allowed for observed limits, but invalid for expected limits. For zero observations the limit is `-ln(1 - cl)` for every background where the calculation succeeds.
- Use `f64` when `f32` cannot represent the required background tail.

## Related tasks and functions

- [Poisson probabilities and Garwood limits](poisson-probabilities-and-confidence-limits.md) bounds a mean without background subtraction.
- [Asymptotic profile likelihood](asymptotic-profile-likelihood-p-values.md) computes `cls_from_q` from supplied test statistics.
- [Choose a function](index.md#which-function-do-i-need).
