# Methods of src/cls.rs

Notation: `P(N <= n; mu)` is the Poisson distribution function (`poisson_cdf`).

## cls_values

What it calculates: `CLs+b`, `CLb` and `CLs` for an observed count `n`, signal `s` and background `b`.

Equation: `CLs+b = P(N <= n; s + b)`, `CLb = P(N <= n; b)`, `CLs = CLs+b / CLb`.

Steps: check `n <= 1e6`, `s >= 0`, `b` and `s + b` in the mean range; compute both distribution functions;
`NoValue` when `CLb` is below the smallest normal number; return the three numbers.

Definition: the three numbers are defined by the equation. The name CLs is that of Read (2002); that paper
was not read, and the definition above is the one the code uses.

## cls_upper_limit

What it calculates: the signal `s_up` with `CLs(s_up) = 1 - cl`.

Equation: `P(N <= n; s_up + b) / P(N <= n; b) = 1 - cl`.

Steps: check `n`, `b`, `cl` in (0, 1). Compute `CLb` (`NoValue` if tiny). Solve
`f(s) = P(N <= n; s + b) / CLb - (1 - cl) = 0` for the decreasing function `f` on the bracket
`[0, n + 1]` with the private bracketing solver.

Definition: `s_up` is the root of the equation; `f` is strictly decreasing in `s`, so the root is unique.

## cls_expected_limits

What it calculates: five expected limits, at the background counts that sit at the quantiles of the
Poisson law of `b`.

Equation: the quantile levels are `Phi(-2)`, `Phi(-1)`, 1/2, `Phi(1)`, `Phi(2)`. For each level `q`, `n_q` is the
smallest `n` with `P(N <= n; b) >= q`, and the limit is `cls_upper_limit(n_q, b, cl)`.

Steps: check `b > 0` in range and `cl`; for each level count up from `n = 0` (`NoValue` when `n` reaches
1e6), then solve as in `cls_upper_limit`.

Definition: as the equation states.
