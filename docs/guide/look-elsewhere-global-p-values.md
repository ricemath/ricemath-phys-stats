# Correct for the look-elsewhere effect

Compute a dimensionless global p-value bound and trials factor with the Gross-Vitells up-crossing method, or a Sidak global p-value for independent trials. Run the example as a function body returning `Result<(), Error>`.

## Compute a global bound or combine independent trials

```rust
use ricemath_phys_stats::{Error, gross_vitells_p_global, p_value_from_q};
use ricemath_phys_stats::{sidak_p_global, trials_factor};

let q = 25.0_f64; // Dimensionless local test statistic, not Z.
let n_ref = 2.0; // Expected number of up-crossings at the reference level.
let q_ref = 1.0; // Dimensionless reference test-statistic level.
let [p_local, _] = p_value_from_q(q)?;
let bound = gross_vitells_p_global(q, n_ref, q_ref)?;
let factor = trials_factor(q, n_ref, q_ref)?;
let independent = sidak_p_global(p_local, 100.0)?;
println!("Local p={p_local}; Gross-Vitells bound={bound}, factor={factor}");
println!("Sidak global p for independent trials={independent}");
assert!(bound >= p_local && factor >= 1.0);
assert!(independent >= p_local && independent <= 1.0);
Ok::<(), Error>(())
```

The Sidak calculation describes a separate independent-trials model. It is not an alternative estimate for the same up-crossing inputs.

## Inputs and units

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `q`, `q_ref` | Dimensionless test-statistic levels | Finite, nonnegative | `InvalidInput` |
| `n_ref` | Expected up-crossing count | Finite, nonnegative | `InvalidInput` |
| `p_local` for Sidak | Dimensionless probability | Finite, `[0, 1]` | `InvalidInput` |
| `trials` for Sidak | Dimensionless trial count | Finite floating point, `>= 1` | `InvalidInput` |

The Gross-Vitells method here covers a search over one parameter with one degree of freedom. Domains and formulas: [spec](../../spec/lee.yaml), [rustdoc](../../src/lee.rs).

## Handle errors

Propagate `Error` with `?`, or display it to identify the first invalid argument.
Gross-Vitells returns `NoValue` for a nonfinite bound. `trials_factor` also returns `NoValue` for a local tail below the type's smallest positive normal value or a nonfinite ratio. Use `f64` when `f32` cannot represent that denominator.

## Accuracy on validated inputs ([report](../validation-report.json))

| Function | f64 | f32 |
|---|---|---|
| `gross_vitells_p_global` | 7.318e0 | 3.764e0 |
| `trials_factor` | 2.005e1 | 1.412e1 |
| `sidak_p_global` | 8.551e-1 | 3.787e-1 |

Table values are worst errors in `eps * scale` units. `eps` is machine epsilon; `scale` is the fixture scale. These measure numerical evaluation, not the tightness of the up-crossing bound. Each row uses `k * eps * scale`; see [PLAN](../../PLAN.md).

## Pitfalls with bounds and trial counts

- Gross-Vitells returns `Q(sqrt(q)) + n_ref * exp(-(q - q_ref) / 2)`. This bound is not clipped to one and can exceed one; do not pass such a value to `z_from_p`.
- `n_ref` is an expected up-crossing count at `q_ref`, not a count of independent trials. The trials factor is the bound divided by the local p-value.
- Sidak assumes independence: `1 - (1 - p_local)^trials`. It accepts endpoint p-values zero and one; one trial preserves the local probability.
- Use `q`, not Gaussian Z. Higher-dimensional searches and other degrees of freedom are outside this release's scope.

## Related tasks and functions

- [Asymptotic profile likelihood](asymptotic-profile-likelihood-p-values.md) supplies the local half-chi-square conversion.
- [Gaussian conversions](gaussian-p-values-and-significances.md) uses `z_from_p` for a representable global probability strictly between zero and one.
- [Choose a function](index.md#which-function-do-i-need).
