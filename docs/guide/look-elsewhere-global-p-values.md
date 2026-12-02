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

Gross-Vitells returns `NoValue` for a nonfinite bound. `trials_factor` also returns `NoValue` for a local tail below the type's smallest positive normal value or a nonfinite ratio. Use `f64` when `f32` cannot represent that denominator.

## Accuracy on validated inputs ([report](../validation-report.json))

The [validation report](../validation-report.json) gives worst errors for each function and float type in `eps * scale` units, not universal bounds. Each fixture uses its own `k * eps * scale` bound; see [PLAN](../../PLAN.md). Numerical fixture errors do not measure the tightness of the up-crossing bound.

## Pitfalls with bounds and trial counts

- Gross-Vitells returns `Q(sqrt(q)) + n_ref * exp(-(q - q_ref) / 2)`. This bound is not clipped to one and can exceed one; do not pass such a value to `z_from_p`.
- `n_ref` is an expected up-crossing count at `q_ref`, not a count of independent trials. The trials factor is the bound divided by the local p-value.
- Sidak assumes independence: `1 - (1 - p_local)^trials`. It accepts endpoint p-values zero and one; one trial preserves the local probability.
- Use `q`, not Gaussian Z. Higher-dimensional searches and other degrees of freedom are outside this release's scope.

## Related tasks and functions

[Asymptotic profile likelihood](asymptotic-profile-likelihood-p-values.md); [Gaussian conversions](gaussian-p-values-and-significances.md); [Choose a function](index.md#which-function-do-i-need).
