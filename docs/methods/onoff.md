# Methods of src/onoff.rs

Model: `n_on ~ Pois(s + b)`, `n_off ~ Pois(tau b)`. The ratio of the on region to the off region is
`alpha = 1 / tau`. `h(x) = (1 + x) ln(1 + x) - x` as in docs/methods/asimov.md.

## li_ma_z

What it calculates: the Li and Ma significance of a source over the background.

Equation: with `N = n_on + n_off`: `Z = sign(n_on - alpha n_off) sqrt(2 (e_on h(x_on) + e_off h(x_off)))`,
`e_on = alpha N / (1 + alpha)`, `e_off = N / (1 + alpha)`, `x_on = (n_on - alpha n_off) / (alpha N)`,
`x_off = -(n_on - alpha n_off) / N`.

Steps: check counts and `alpha > 0`. `N = 0` gives 0. Compute the four quantities, the sum, the root
(`NoValue` when not finite) and the sign of `n_on - alpha n_off`.

Source: Li and Ma (1983); not read here. Gap.

## onoff_profile_b

What it calculates: the background `b` that maximises the likelihood for a fixed signal `s`.

Equation: `(1 + tau) b^2 + ((1 + tau) s - N) b - n_off s = 0`, positive root.

Steps: check counts, `tau > 0`, `s >= 0`. With `u = 1 + tau`, `B = u s - N`, `disc = B^2 + 4 u n_off s`: for
`B <= 0`, `b = (sqrt(disc) - B) / (2 u)`; for `B > 0`, `b = 2 n_off s / (B + sqrt(disc))` (the same root, no cancellation).

Derivation: `ln L = n_on ln(s + b) - (s + b) + n_off ln(tau b) - tau b + const`. Setting the derivative
in `b` to 0: `n_on / (s + b) + n_off / b - (1 + tau) = 0`. Multiply by `b (s + b)`:
`n_on b + n_off (s + b) - (1 + tau) b (s + b) = 0`, which is the quadratic above. The product of its roots is
`-n_off s / (1 + tau) <= 0`, so one root is non-negative. The second form of the root is the first
multiplied by its conjugate.

## onoff_q

What it calculates: the likelihood-ratio statistic `q(s)` of the on/off model against the saturated model.

Equation: `q(s) = 2 sum e h(n / e - 1)` over the two regions, with `e_on = s + b_hat` and `e_off = tau b_hat`.

Steps: `b_hat` from `onoff_profile_b`; each term is `e` when `n = 0`, `NoValue` for `e <= 0` with `n > 0`, otherwise
`e h((n - e)/e)`; the result is twice the sum.

Derivation: the saturated model has means `n_on` and `n_off`. `q = -2 ln( L(s, b_hat) / L_sat )` and
`ln L(e) - ln L(n) = n ln(e / n) - e + n` for one count (`= -e h(n/e - 1)`); the two regions add.

## onoff_p_bi

What it calculates: the p-value of the binomial form of the on/off test.

Steps: check counts and `tau > 0`. `n_on = 0` gives 1. Otherwise `rho = 1 / (1 + tau)` and
`beta_cdf(rho, n_on, n_off + 1)`.

Source: none in this register, no derivation here. Gap.

## onoff_z_bi

What it calculates: the significance of `onoff_p_bi`.

Steps: as `onoff_p_bi`; `n_on = 0` is `NoValue`. For `p > 1/2` the other tail `beta_cdf(tau/(1+tau), n_off + 1, n_on)`
is used and the sign of the result is negative. A tail below the smallest normal number is `NoValue`. The result
is `z_from_p(tail)`.

Source: none in this register, no derivation here. Gap.
