# Methods of src/asymptotic.rs

Notation: `Q(z)` is the upper tail of the standard normal law, `Phi` its distribution function.

## p_value_from_q

What it calculates: the p-value and the significance of a test statistic `q` (one-sided, asymptotic).

Equation: `Z = sqrt(q)`, `p = Q(Z)`.

Steps: check `q >= 0`; `z = sqrt(q)`; return `[Q(z), z]`.

Range and errors: `InvalidInput` for `q` below 0 or not finite.

Source: the asymptotic law of `q` is published by Cowan et al. (2011); it was not read, so the function
is a gap.

## p_value_q_tilde

What it calculates: the same for the statistic `q~` of a bounded parameter.

Equation: with `r = (mu / sigma)^2`: `Z = sqrt(q)` for `q <= r`, and `Z = (q + r) / (2 mu / sigma)` above;
`p = Q(Z)`.

Steps: check `q >= 0` and `mu_over_sigma > 0`; compute `r`; choose the branch; error if `Z` is not finite;
return `[Q(Z), Z]`.

Source: Cowan et al. (2011), not read; gap.

## cls_from_q

What it calculates: the ratio `CLs = p_(s+b) / (1 - p_b)` in the asymptotic form.

Equation: `CLs = Q(sqrt q) / Phi(sqrt(q_A) - sqrt q)`.

Steps: check `q >= 0`, `q_asimov >= 0`; numerator `Q(sqrt q)`; denominator `Phi(sqrt(q_A) - sqrt q)`; `NoValue`
when the denominator is below the smallest normal number or the ratio is not finite.

Source: Cowan et al. (2011), not read; gap.

## expected_cls_limit

What it calculates: the expected upper limit on a signal strength, at `n_sigma` standard deviations of the
background-only band, for a parameter with standard deviation `sigma`.

Equation: `mu_up = sigma (Phi^-1(1 - alpha Phi(N)) + N)` with `alpha = 1 - cl` and `N = n_sigma`.

Steps: check `sigma > 0`, `cl` in (0, 1), `n_sigma` finite; `p = alpha * Phi(N)`; `NoValue` when `p` is below
the smallest normal number or at least 1; `z = z_from_p(p)`; return `sigma (z + N)`; `NoValue` when not finite.
(`Phi^-1(1 - p)` is the value `z_from_p(p)`.)

Source: Cowan et al. (2011), not read; gap.
