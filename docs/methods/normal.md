# Methods of src/normal.rs

Notation: `erfc` is the complementary error function (from `libm`).

## normal_sf

Equation: `Q(z) = 1 - Phi(z) = erfc(z / sqrt 2) / 2`, the area of the standard normal density to the right of `z`.

Steps: `InvalidInput` for NaN; otherwise `erfc(z / sqrt 2) / 2` (with `erfc` the complementary error function of `libm`; the
form keeps small tails exact). Infinite `z` gives 0 or 1.

Definition: `Q(z)` is the integral of `exp(-t^2/2) / sqrt(2 pi)` from `z` to infinity; the identity with `erfc` is
the definition of `erfc`, `erfc(x) = 2/sqrt(pi) * integral from x to infinity of exp(-t^2) dt`, after the
substitution `t -> t / sqrt 2`.

## normal_cdf

Equation: `Phi(z) = erfc(-z / sqrt 2) / 2`.

Steps: `InvalidInput` for NaN; otherwise the formula.

Definition: the integral of the density from minus infinity to `z`; same substitution as `normal_sf`.

## z_from_p

What it calculates: the `Z` with `Q(Z) = p`.

Steps: check `p` at least the smallest normal number and below 1. For `p > 1/2` work with `r = 1 - p` and negate the
result. `r >= 1/2` gives 0. Start at `z = sqrt(-2 ln r)`. Repeat at most 100 times: `q = Q(z)`, `phi = exp(-z^2/2) /
sqrt(2 pi)`, `z_new = z + (ln q - ln r) q / phi`; accept while `z_new < z` and stop at the first step that
does not lower `z`.

Definition: `Z` is the inverse of `Q`, which is strictly decreasing. The step is Newton's step on `f(z) = ln Q(z) - ln r`, since
`f'(z) = -phi / Q`.
