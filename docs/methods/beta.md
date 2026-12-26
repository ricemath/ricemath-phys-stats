# Methods of src/beta.rs

## beta_cdf

What it calculates: the regularised incomplete beta function `I_x(a, b)`.

Equation: `I_x(a, b) = (1 / B(a, b)) * integral from 0 to x of t^(a-1) (1 - t)^(b-1) dt`, for `x` in
[0, 1], `a, b > 0`.

Steps: check `x` in [0, 1] and `a`, `b` in (0, 2e6]. `x <= 0` gives 0 and `x >= 1` gives 1. With
`y = 1 - x`: if `x <= (a + 1) / (a + b + 2)` the value is `D(x, y, a, b) / a * F`, otherwise
`1 - D(y, x, b, a) / b * F'` (the same with the roles swapped). `D = sqrt(a b / (2 pi (a + b))) *
exp(corr - dev)` is the density factor `x^a y^b / B(a, b)` written with the Stirling remainder
(`corr`) and the deviance terms `bd0` (`dev`); `bd0` uses a series in `(u - mu)/(u + mu)` when the
two are within 10 percent. `F` is the continued fraction in the form of the modified Lentz method (start
value 1e-30 as a guard, at most 100000 terms, stop when `|delta - 1| <= eps`; `NoValue` when it does not
converge or is not finite). The result is clipped to [0, 1].

Definition: `I_x(a, b)` as given in the equation. The continued fraction is a way to compute it; the
function states the value of the integral.

## beta_quantile

What it calculates: the `x` with `I_x(a, b) = p`.

Steps: check `p` in (0, 1) and the shapes. If `beta_cdf` at the smallest normal number is already at least
`p`, return `NoValue`. Bisect on [smallest normal, 1]: the midpoint `mid` goes to the upper end when
`beta_cdf(mid) >= p`, else to the lower end; stop when the midpoint no longer lies strictly between the ends,
and return the upper end.

Definition: the quantile is the smallest `x` with `I_x(a, b) >= p`; `I` is continuous and increasing, so bisection
finds it up to the spacing of the number type.
