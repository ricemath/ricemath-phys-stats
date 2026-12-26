# Methods of src/fc_gauss.rs

Notation: `m` is the true mean (at least 0), `x` the measurement, unit width. `Q` is the upper normal
tail. `d = Q^-1((1 - cl) / 2)`.

## fc_gauss_acceptance

What it calculates: the acceptance interval `[x1, x2]` of a Gaussian measurement with a mean bounded at 0,
ordered by the likelihood ratio `R(x)` of the density at `x` to the density at the best allowed mean,
which is given here by `ln R = -(x - m)^2/2` for `x >= 0` and `x m - m^2/2` for `x < 0`.

Equation: `R(x1) = R(x2)` and `Phi(x2 - m) - Phi(x1 - m) = cl`. For `x1 < 0`, `x2 = m + sqrt(m^2 - 2 x1 m)`.

Steps: check `m >= 0` finite and `cl` in (0, 1). For `m >= d`: `[m - d, m + d]`. For `m = 0`: `[-inf, Q^-1(1 - cl)]`
when `cl >= 1/2`, else `[-Q^-1(1/2 - cl), 0]`. Otherwise find `x1 < 0` by doubling a bracket and
bisection (at most 400 halvings) on `Q(x2 - m) + Q(m - x1) = 1 - cl`, then `x2` from the relation above.

Source: Feldman and Cousins (1998), Eqs. (4.2), (4.3), p. 9 of the arXiv version: `mu_best = max(0, x)`, `R(x) = exp(-(x - mu)^2 / 2)` for `x >= 0` and `exp(x mu - mu^2 / 2)` for `x < 0`. The place was read by the planner, 2026-12-26; the code agrees in form, constants and range.

## fc_gauss_interval

What it calculates: the confidence interval `[m_lo, m_hi]` for the mean, given `x`.

Steps: `m_hi`: for `x >= 0` it is `x + d`; for `x < 0` the code returns `NoValue` when `x` lies below the lower
end of the acceptance interval at `m = 0`, otherwise it finds the `m` in [0, d] where the lower end
`x1(m)` meets `x` by bisection. `m_lo`: 0 when `x` is at most the upper end at `m = 0`; `x - d` when
`x >= 2 d`; otherwise bisection on the upper end `x2(m)` over [0, d].

Source: Feldman and Cousins (1998), Eqs. (4.2), (4.3), p. 9 of the arXiv version (the interval is the set of means whose acceptance interval holds `x`). The place was read by the planner, 2026-12-26; the code agrees in form, constants and range.

## fc_gauss_interval_sigma

What it calculates: the same interval for a measurement with known width `sigma`.

Derivation: if `x ~ N(m, sigma^2)` then `x / sigma ~ N(m / sigma, 1)`. The interval of `m / sigma` for the
observed `x / sigma` is `[lo, hi]` from `fc_gauss_interval`, so the interval of `m` is `[sigma lo, sigma hi]`.
The code checks `sigma > 0`, and returns `NoValue` when a scaled end is not finite. The correctness of the
unit-width interval is that of `fc_gauss_interval`, which is a gap.
