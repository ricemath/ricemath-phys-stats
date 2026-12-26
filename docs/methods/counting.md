# Methods of src/counting.rs

## discovery_p_value

What it calculates: the p-value and the significance of an observed count `n` over a known background `b`.

Equation: `p = P(N >= n; b) = 1 - P(N <= n - 1; b)`, `Z = Q^-1(p)` (the `Z` with upper normal tail `p`).

Steps: check `1 <= n <= 1e6`, `b > 0`. `p` = `poisson_sf(n, b)`. `NoValue` when `p` is below the smallest
normal number or not below 1. `Z = z_from_p(p)`. Return `[p, Z]`.

Definition: `p` and `Z` are defined by the equation.

## lr_discovery_z

What it calculates: the signed likelihood-ratio significance of a count `n` against `b`.

Equation: `Z = sign(n - b) sqrt(2 (n ln(n / b) - n + b))`, and for `n = 0`, `Z = -sqrt(2 b)`.

Steps: check `n <= 1e6`, `b > 0`. For `n = 0` return `-sqrt(2 b)`. Otherwise `x = (n - b) / b`,
`Z = sqrt(2 b h(x))` with `h` as in docs/methods/asimov.md, negated when `x < 0`. `NoValue` when not finite.

Derivation: with `L(mu) = mu^n e^-mu / n!` and the best fit `mu_hat = n`, `q = -2 ln( L(b) / L(n) ) =
2 (n ln(n / b) - n + b)`; for `n = 0` this is `2 b`. With `x = (n - b)/b`, `b h(x) = n ln(n/b) - n + b`, so
`q = 2 b h(x)`. The significance is defined as `sqrt(q)` with the sign of `n - b`.

## discovery_count

What it calculates: the smallest count `n` that gives a significance of at least `z` over background `b`.

Equation: `n = min { n : P(N >= n; b) <= Q(z) }`.

Steps: check `b > 0`, `z > 0`. `p0 = Q(z)`. Double `hi` from 1 until `P(N >= hi; b) <= p0` (`NoValue` above
1e6). Then bisect between `lo` and `hi` on the monotone function `n -> P(N >= n; b)` and return `hi`.

Definition: the count is the least integer that meets the stated inequality.
