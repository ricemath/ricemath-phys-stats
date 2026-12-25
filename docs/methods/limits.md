# Methods of src/limits.rs

Notation: `P(N <= n; mu)` Poisson distribution function; `P(N >= n; mu)` its upper tail.

## upper_limit

Equation: the `mu_up` with `P(N <= n; mu_up) = 1 - cl`.

Steps: check `n <= 1e6`, `cl` in (0, 1). Solve `P(N <= n; mu) - (1 - cl) = 0` for the decreasing function on
the bracket `[0, n + 1]` with the private bracketing solver.

Definition: the classical upper limit is the root of the equation. Garwood (1936) gives the same limit in terms
of the chi-square law; the paper was not read here.

## lower_limit

Equation: the `mu_lo` with `P(N >= n; mu_lo) = 1 - cl`; 0 for `n = 0`.

Steps: as `upper_limit` with the function `(1 - cl) - P(N >= n; mu)` on `[0, n]`.

Definition: the root of the equation.

## central_interval

Equation: `[mu_lo, mu_up]` with `P(N >= n; mu_lo) = (1 - cl)/2` and `P(N <= n; mu_up) = (1 - cl)/2`.

Steps: `alpha = (1 - cl)/2`; the lower end as in `lower_limit`, the upper as in `upper_limit`, with `alpha`.

Definition: the roots of the two equations.
