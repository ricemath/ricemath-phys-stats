# Methods of src/asymptotic.rs

Notation: `Q(z)` is the upper tail of the standard normal law, `Phi` its distribution function.

## p_value_from_q

What it calculates: the p-value and the significance of a test statistic `q` (one-sided, asymptotic).

Equation: `Z = sqrt(q)`, `p = Q(Z)`.

Steps: check `q >= 0`; `z = sqrt(q)`; return `[Q(z), z]`.

Range and errors: `InvalidInput` for `q` below 0 or not finite.

Source: Cowan et al. (2011), Eqs. (52), (53), p. 15 and Eqs. (59), (60), p. 16 of the arXiv version: `p = 1 - Phi(sqrt q)`, `Z = sqrt q`. The place was read by the planner, 2026-12-26; the code agrees in form, constants and range.

## p_value_q_tilde

What it calculates: the same for the statistic `q~` of a bounded parameter.

Equation: with `r = (mu / sigma)^2`: `Z = sqrt(q)` for `q <= r`, and `Z = (q + r) / (2 mu / sigma)` above;
`p = Q(Z)`.

Steps: check `q >= 0` and `mu_over_sigma > 0`; compute `r`; choose the branch; error if `Z` is not finite;
return `[Q(Z), Z]`.

Source: Cowan et al. (2011), Eqs. (66), (67), (68), p. 17 of the arXiv version: `Z = sqrt q` for `0 < q <= mu^2/sigma^2`, `Z = (q + mu^2/sigma^2) / (2 mu/sigma)` above, `p = 1 - Phi(Z)`. The place was read by the planner, 2026-12-26; the code agrees in form, constants and range.

## cls_from_q

What it calculates: the ratio `CLs = p_(s+b) / (1 - p_b)` in the asymptotic form.

Equation: `CLs = Q(sqrt q) / Phi(sqrt(q_A) - sqrt q)`.

Steps: check `q >= 0`, `q_asimov >= 0`; numerator `Q(sqrt q)`; denominator `Phi(sqrt(q_A) - sqrt q)`; `NoValue`
when the denominator is below the smallest normal number or the ratio is not finite.

Definition: `CLs = p_(s+b) / (1 - p_b)` (Cowan et al. (2011), text after Eq. (76), p. 19 of the arXiv version).

Derivation: let the estimator `m` of the parameter be Gaussian with width `sigma`, and let `q = (mu - m)^2 / sigma^2` for
`m <= mu`, the Wald form. 1. Under the hypothesis with strength `mu`, `m` has mean `mu`, so `sqrt q = (mu - m)/sigma`
is a standard normal variable and `p_(s+b) = P(q' >= q) = Q(sqrt q)`. 2. Under the background-only
hypothesis `m` has mean 0, so `sqrt q' = (mu - m)/sigma` is normal with width 1 and mean `mu / sigma`. The Asimov
data set has `m = 0` and gives `q_A = mu^2 / sigma^2`, so the mean is `sqrt(q_A)`. 3. Then
`1 - p_b = P(q' >= q | b) = P(sqrt q' >= sqrt q) = 1 - Phi(sqrt q - sqrt(q_A)) = Phi(sqrt(q_A) - sqrt q)`.
4. The ratio of steps 1 and 3 is the equation of this section, with `q` as `q` and `q_asimov` as `q_A`.

## expected_cls_limit

What it calculates: the expected upper limit on a signal strength, at `n_sigma` standard deviations of the
background-only band, for a parameter with standard deviation `sigma`.

Equation: `mu_up = sigma (Phi^-1(1 - alpha Phi(N)) + N)` with `alpha = 1 - cl` and `N = n_sigma`.

Steps: check `sigma > 0`, `cl` in (0, 1), `n_sigma` finite; `p = alpha * Phi(N)`; `NoValue` when `p` is below
the smallest normal number or at least 1; `z = z_from_p(p)`; return `sigma (z + N)`; `NoValue` when not finite.
(`Phi^-1(1 - p)` is the value `z_from_p(p)`.)

Derivation: the code uses the `CLs` of `cls_from_q` (derivation there). The median band of N standard
deviations has the estimate `m = N sigma` under the background-only hypothesis, so `sqrt q = mu / sigma - N` and
`sqrt(q_A) - sqrt q = N`. 1. `CLs = Q(mu/sigma - N) / Phi(N)`. 2. The upper limit at level `cl` is the `mu`
with `CLs = alpha`, `alpha = 1 - cl`, so `Q(mu/sigma - N) = alpha Phi(N)`. 3. `Q(x) = p` has the solution
`x = Phi^-1(1 - p) = z_from_p(p)`, thus `mu = sigma (z_from_p(alpha Phi(N)) + N)`. The test
`expected_cls_limit_solves_the_derived_equation` checks the equation of step 2 with the result of the code.
